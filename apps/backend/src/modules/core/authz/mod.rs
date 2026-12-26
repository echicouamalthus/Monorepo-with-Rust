//! Autorisation partagée.
//!
//! Chaque module déclare ses capabilities dans le code, sous la forme `<domaine>.<action>`
//! (ex. `users.invite`). Les rôles, en base (module `auth`), regroupent ces capabilities.
//! `core` ne connaît pas `auth` : il passe par le contrat [`Authorizer`], que `auth` enregistre.

use async_trait::async_trait;
use laravel::container::Inject;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// Un droit déclaré par un module.
pub trait Capability: Copy + 'static {
    /// Nom stable, stocké en base : `<domaine>.<action>`.
    fn name(self) -> &'static str;

    /// Toutes les capabilities du module.
    fn all() -> &'static [Self];

    /// Sa place dans la grille des permissions effectives (S28, D-111).
    fn spec(self) -> CapabilitySpec;
}

/// Colonne de la grille des permissions (S28). `Other` : un droit qui n'entre dans aucune
/// colonne (suspendre, agir en tant que…), affiché sous le nom de la ressource (D-111).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum GridAction {
    View,
    Create,
    Update,
    Delete,
    Export,
    Approve,
    Other,
}

impl GridAction {
    /// Les colonnes, dans l'ordre de la maquette.
    pub const COLUMNS: [GridAction; 6] = [
        Self::View,
        Self::Create,
        Self::Update,
        Self::Delete,
        Self::Export,
        Self::Approve,
    ];
}

/// Portée d'un droit accordé à un rôle (D-032) : ses données, celles de son équipe, ou tout.
/// L'ordre va de la plus étroite à la plus large.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Own,
    Team,
    All,
}

impl Scope {
    /// La valeur stockée dans `role_capability.scope`.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Own => "own",
            Self::Team => "team",
            Self::All => "all",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "own" => Some(Self::Own),
            "team" => Some(Self::Team),
            "all" => Some(Self::All),
            _ => None,
        }
    }
}

/// Portées admises par un droit dans l'éditeur de rôle (05 §4).
pub const ANY_SCOPE: &[Scope] = &[Scope::Own, Scope::Team, Scope::All];
pub const TEAM_OR_ALL: &[Scope] = &[Scope::Team, Scope::All];
pub const OWN_OR_ALL: &[Scope] = &[Scope::Own, Scope::All];
pub const ALL_ONLY: &[Scope] = &[Scope::All];

/// Ce qu'un droit représente dans la grille. Les textes sont des clés de traduction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapabilitySpec {
    pub name: &'static str,
    /// Groupe de ressources (`core.grid.administration` : les groupes de même clé se suivent et fusionnent).
    pub group: &'static str,
    /// Ressource, une ligne de la grille (`users.grid.accounts`).
    pub resource: &'static str,
    /// Sous-titre de la ressource.
    pub resource_hint: &'static str,
    pub action: GridAction,
    /// Libellé du droit, montré quand `action` vaut `Other`.
    pub label: &'static str,
    /// La ressource dans une phrase (« les comptes utilisateurs »), pour le panneau « En clair » (S41).
    pub object: &'static str,
    /// Portées proposées par l'éditeur de rôle (05 §4), de la plus étroite à la plus large.
    pub scopes: &'static [Scope],
}

/// Les capabilities du socle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreCapability {
    /// Ouvrir la zone `/admin`.
    AdminAccess,
}

impl Capability for CoreCapability {
    fn name(self) -> &'static str {
        match self {
            Self::AdminAccess => "admin.access",
        }
    }

    fn all() -> &'static [Self] {
        &[Self::AdminAccess]
    }

    fn spec(self) -> CapabilitySpec {
        CapabilitySpec {
            name: self.name(),
            group: "core.grid.administration",
            resource: "core.grid.admin_area",
            resource_hint: "core.grid.admin_area_hint",
            action: GridAction::View,
            label: "core.grid.admin_access",
            object: "core.grid.admin_area_object",
            scopes: ALL_ONLY,
        }
    }
}

/// Répond « l'utilisateur de cette requête a-t-il cette capability ? ». Implémenté par `auth`.
#[async_trait]
pub trait Authorizer: Send + Sync {
    /// Y a-t-il un utilisateur connecté (session) sur cette requête ?
    async fn authenticated(&self, request: &Request) -> laravel::Result<bool>;

    async fn allows(&self, request: &Request, capability: &str) -> laravel::Result<bool>;
}

/// Les équipes vues par l'autorisation (D-062, D-123) : `auth` y lit les rôles hérités et les
/// coéquipiers d'un compte sans importer `teams`, qui l'implémente.
#[async_trait]
pub trait TeamDirectory: Send + Sync {
    /// Les rôles par défaut des équipes actives de ce compte (RG-07).
    async fn inherited_role_ids(&self, user_id: u64) -> laravel::Result<Vec<u64>>;

    /// Les équipes actives dont ce compte est membre.
    async fn team_ids(&self, user_id: u64) -> laravel::Result<Vec<u64>>;

    /// Les membres de ces équipes, sans doublon.
    async fn member_ids(&self, team_ids: &[u64]) -> laravel::Result<Vec<u64>>;
}

/// Ce qu'un droit laisse atteindre selon sa portée : tout, ou seulement ces ids (des comptes ou
/// des équipes, selon la ressource). `Only` vide : rien.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    All,
    Only(Vec<u64>),
}

impl Reach {
    pub fn nothing() -> Self {
        Self::Only(Vec::new())
    }

    pub fn contains(&self, id: u64) -> bool {
        match self {
            Self::All => true,
            Self::Only(ids) => ids.contains(&id),
        }
    }

    /// Les ids atteints, `None` pour tout : à passer à un filtre `is_in` de requête.
    pub fn ids(&self) -> Option<&[u64]> {
        match self {
            Self::All => None,
            Self::Only(ids) => Some(ids),
        }
    }
}

/// Middleware : 403 si l'utilisateur n'a pas `capability`.
#[middleware]
pub async fn require(
    authorizer: Inject<dyn Authorizer>,
    request: Request,
    next: Next,
    capability: &'static str,
) -> laravel::Result<Response> {
    laravel::abort_unless(authorizer.allows(&request, capability).await?, 403)?;

    Ok(next.run(request).await)
}

/// Toutes les capabilities déclarées par les modules, remplie par la racine de composition
/// (`app.rs`). Un module la demande par injection sans importer les autres modules.
pub struct CapabilityCatalog {
    names: Vec<&'static str>,
    specs: Vec<CapabilitySpec>,
}

impl CapabilityCatalog {
    pub fn new(specs: Vec<CapabilitySpec>) -> Self {
        Self {
            names: specs.iter().map(|spec| spec.name).collect(),
            specs,
        }
    }

    pub fn all(&self) -> &[&'static str] {
        &self.names
    }

    /// Dans l'ordre de déclaration : celui des groupes et des ressources de la grille.
    pub fn specs(&self) -> &[CapabilitySpec] {
        &self.specs
    }

    pub fn contains(&self, capability: &str) -> bool {
        self.names.contains(&capability)
    }
}
