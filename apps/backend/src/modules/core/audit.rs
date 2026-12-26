//! Journal d'audit partagé (RG-18, D-061, D-062).
//!
//! Chaque module écrit ses entrées par le contrat [`AuditLog`], que le module `audit`
//! implémente ; aucun module n'importe `audit`. Les codes viennent de 05 §5.1.

use async_trait::async_trait;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

/// Qui agit, et d'où : l'utilisateur connecté et son navigateur. `None` = le système.
#[derive(Clone, Debug, Default)]
pub struct Origin {
    pub actor_id: Option<u64>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

impl Origin {
    pub fn from_request(request: &Request, actor_id: Option<u64>) -> Self {
        Self {
            actor_id,
            ip_address: Some(request.ip().to_string()),
            user_agent: request.header("user-agent").map(str::to_owned),
        }
    }

    /// Une action du système (tâche planifiée, seeder).
    pub fn system() -> Self {
        Self::default()
    }

    /// Une entrée `code` faite depuis cette origine.
    pub fn entry(&self, code: &'static str) -> AuditEntry {
        AuditEntry {
            code,
            origin: self.clone(),
            target_type: None,
            target_id: None,
            before: None,
            after: None,
            at: None,
        }
    }
}

/// Une entrée à écrire. `before` et `after` ne contiennent jamais de secret.
#[derive(Clone, Debug)]
pub struct AuditEntry {
    pub code: &'static str,
    pub origin: Origin,
    pub target_type: Option<&'static str>,
    pub target_id: Option<u64>,
    pub before: Option<Value>,
    pub after: Option<Value>,
    /// Date de l'événement quand ce n'est pas maintenant (données de démonstration).
    pub at: Option<Timestamp>,
}

impl AuditEntry {
    pub fn target(mut self, kind: &'static str, id: u64) -> Self {
        self.target_type = Some(kind);
        self.target_id = Some(id);
        self
    }

    pub fn before(mut self, value: Value) -> Self {
        self.before = Some(value);
        self
    }

    pub fn after(mut self, value: Value) -> Self {
        self.after = Some(value);
        self
    }

    pub fn at(mut self, at: Timestamp) -> Self {
        self.at = Some(at);
        self
    }

    /// Écrit l'entrée par le contrat enregistré.
    pub async fn record(self) -> laravel::Result<()> {
        laravel::resolve::<dyn AuditLog>().await?.record(self).await
    }
}

/// Une entrée lue dans le journal.
#[derive(Clone, Debug)]
pub struct AuditRecord {
    pub id: u64,
    pub occurred_at: Timestamp,
    pub code: String,
    pub actor_id: Option<u64>,
    pub target_type: Option<String>,
    pub target_id: Option<u64>,
    pub before: Option<Value>,
    pub after: Option<Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

/// Ce qu'un module demande au journal.
#[async_trait]
pub trait AuditLog: Send + Sync {
    async fn record(&self, entry: AuditEntry) -> laravel::Result<()>;

    /// Les entrées faites par l'utilisateur `user_id` ou portant sur lui, les plus récentes
    /// d'abord, limitées à `codes` s'il y en a ; avec le nombre total d'entrées trouvées.
    async fn about_user(&self, user_id: u64, codes: &[&str], limit: u64) -> laravel::Result<(Vec<AuditRecord>, u64)>;

    /// Pour chaque cible `target_type` de `ids`, sa dernière entrée parmi `codes` (« modifié le
    /// 18 déc. par Awa Mensah », S40). Une cible sans entrée est absente du résultat.
    async fn latest_about(&self, target_type: &str, ids: &[u64], codes: &[&str]) -> laravel::Result<Vec<AuditRecord>>;

    /// Les `limit` dernières entrées parmi `codes` qui visent une cible `target_type` de `ids`,
    /// les plus récentes d'abord (« Activité récente » d'une équipe, S31).
    async fn recent_about(
        &self,
        target_type: &str,
        ids: &[u64],
        codes: &[&str],
        limit: u64,
    ) -> laravel::Result<Vec<AuditRecord>>;
}
