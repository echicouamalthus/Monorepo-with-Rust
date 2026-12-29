use async_trait::async_trait;
use laravel::model::{create, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::modules::core::audit::{AuditEntry, AuditLog, AuditRecord};

/// Une ligne du journal. Aucune route ne la modifie ni ne la supprime (05 §3.5).
#[model(table = "audit_logs")]
pub struct AuditLogEntry {
    pub id: u64,
    pub occurred_at: Timestamp,
    pub code: String,
    /// `user` ou `system` (`api_key` avec les clés API).
    pub actor_type: String,
    pub actor_id: Option<u64>,
    pub impersonator_id: Option<u64>,
    pub target_type: Option<String>,
    pub target_id: Option<u64>,
    pub before: Option<Value>,
    pub after: Option<Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

impl From<AuditLogEntry> for AuditRecord {
    fn from(entry: AuditLogEntry) -> Self {
        Self {
            id: entry.id,
            occurred_at: entry.occurred_at,
            code: entry.code,
            actor_id: entry.actor_id,
            target_type: entry.target_type,
            target_id: entry.target_id,
            before: entry.before,
            after: entry.after,
            ip_address: entry.ip_address,
            user_agent: entry.user_agent,
        }
    }
}

/// Les champs dont la valeur n'entre jamais dans le journal (02 §5.2).
const SECRET_FIELDS: [&str; 5] = ["password", "token", "secret", "recovery_code", "api_key"];

/// `before` ou `after` avec `"***"` à la place de chaque secret, à toute profondeur.
pub fn masked(value: Value) -> Value {
    match value {
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(field, value)| {
                    let secret = SECRET_FIELDS.iter().any(|word| field.to_lowercase().contains(word));
                    let value = if secret && !value.is_null() {
                        Value::from("***")
                    } else {
                        masked(value)
                    };
                    (field, value)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(masked).collect()),
        other => other,
    }
}

/// L'implémentation du contrat, enregistrée par le provider.
pub struct DatabaseAuditLog;

#[async_trait]
impl AuditLog for DatabaseAuditLog {
    async fn record(&self, entry: AuditEntry) -> laravel::Result<()> {
        let actor_type = if entry.origin.actor_id.is_some() {
            "user"
        } else {
            "system"
        };
        let before = entry.before.map(masked);
        let after = entry.after.map(masked);
        let occurred_at = entry.at.unwrap_or_else(|| laravel::now().timestamp());
        create!(AuditLogEntry {
            occurred_at,
            code: entry.code,
            actor_type,
            actor_id: entry.origin.actor_id,
            impersonator_id: None::<u64>,
            target_type: entry.target_type,
            target_id: entry.target_id,
            before: before,
            after: after,
            ip_address: entry.origin.ip_address,
            user_agent: entry.origin.user_agent,
        })
        .await?;
        Ok(())
    }

    async fn about_user(&self, user_id: u64, codes: &[&str], limit: u64) -> laravel::Result<(Vec<AuditRecord>, u64)> {
        let mut query = AuditLogEntry::query().filter(
            AuditLogEntry::actor_id.eq(user_id)
                | (AuditLogEntry::target_type.eq("user") & AuditLogEntry::target_id.eq(user_id)),
        );
        if !codes.is_empty() {
            let codes: Vec<String> = codes.iter().map(|code| (*code).to_owned()).collect();
            query = query.filter(AuditLogEntry::code.is_in(&codes));
        }
        let total = query.clone().count().await?;
        let entries = query
            .order_by(AuditLogEntry::occurred_at.desc())
            .order_by(AuditLogEntry::id.desc())
            .limit(limit)
            .get()
            .await?;
        Ok((entries.into_iter().map(AuditRecord::from).collect(), total))
    }

    async fn latest_about(&self, target_type: &str, ids: &[u64], codes: &[&str]) -> laravel::Result<Vec<AuditRecord>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let codes: Vec<String> = codes.iter().map(|code| (*code).to_owned()).collect();
        let entries = AuditLogEntry::query()
            .filter(
                AuditLogEntry::target_type.eq(target_type)
                    & AuditLogEntry::target_id.is_in(ids)
                    & AuditLogEntry::code.is_in(&codes),
            )
            .order_by(AuditLogEntry::occurred_at.desc())
            .order_by(AuditLogEntry::id.desc())
            .get()
            .await?;
        let mut seen = std::collections::HashSet::new();
        Ok(entries
            .into_iter()
            .filter(|entry| entry.target_id.is_some_and(|id| seen.insert(id)))
            .map(AuditRecord::from)
            .collect())
    }

    async fn recent_about(
        &self,
        target_type: &str,
        ids: &[u64],
        codes: &[&str],
        limit: u64,
    ) -> laravel::Result<Vec<AuditRecord>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let codes: Vec<String> = codes.iter().map(|code| (*code).to_owned()).collect();
        let entries = AuditLogEntry::query()
            .filter(
                AuditLogEntry::target_type.eq(target_type)
                    & AuditLogEntry::target_id.is_in(ids)
                    & AuditLogEntry::code.is_in(&codes),
            )
            .order_by(AuditLogEntry::occurred_at.desc())
            .order_by(AuditLogEntry::id.desc())
            .limit(limit)
            .get()
            .await?;
        Ok(entries.into_iter().map(AuditRecord::from).collect())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::masked;

    #[test]
    fn secrets_are_masked_at_any_depth() {
        let value = masked(json!({
            "name": "Kofi",
            "password": "hunter2",
            "temporary_password": "abc",
            "devices": [{ "api_token": "t0k3n", "label": "Pixel" }],
            "two_factor": { "secret": "BASE32", "recovery_codes": ["a", "b"] },
            "reset_token": null,
        }));
        assert_eq!(
            value,
            json!({
                "name": "Kofi",
                "password": "***",
                "temporary_password": "***",
                "devices": [{ "api_token": "***", "label": "Pixel" }],
                "two_factor": { "secret": "***", "recovery_codes": "***" },
                "reset_token": null,
            })
        );
    }
}
