//! L'onglet Activité (S24) et l'historique des connexions (S23), lus par le contrat d'audit.

use std::collections::HashMap;

use serde_json::Value;

use crate::modules::auth::{User, two_factor};
use crate::modules::core::audit::{AuditLog, AuditRecord};
use crate::modules::core::i18n::message;
use crate::modules::users::contracts::{ActivityEntry, FilterOption, LoginAttempt};
use crate::modules::users::mockup;
use crate::modules::users::queries::devices::device_label;

const LOGINS: [&str; 2] = ["auth.login", "auth.login_failed"];

/// Les filtres de l'onglet et les codes de 05 §5.1 qu'ils retiennent (vide : tout).
const FILTERS: [(&str, &str, &[&str]); 4] = [
    ("all", "users.activity.filter_all", &[]),
    (
        "logins",
        "users.activity.filter_logins",
        &[
            "auth.login",
            "auth.login_failed",
            "auth.session_revoked",
            "user.password_reset",
            "user.password_reset_sent",
            "user.password_changed",
            "user.password_reset_requested",
            "user.two_factor_enabled",
            "user.two_factor_disabled",
            "user.two_factor_reset",
            "user.recovery_codes_regenerated",
            "auth.recovery_code_used",
            "user.impersonation_started",
            "user.impersonation_stopped",
        ],
    ),
    (
        "account",
        "users.activity.filter_account",
        &[
            "user.updated",
            "user.avatar_updated",
            "user.avatar_removed",
            "user.suspended",
            "user.reactivated",
            "user.suspension_lifted",
            "user.deactivated",
            "user.sessions_revoked",
            "user.invited",
            "user.created",
            "invitation.resent",
            "invitation.revoked",
            "invitation.accepted",
            "invitation.expired",
        ],
    ),
    (
        "roles",
        "users.activity.filter_roles",
        &["role.assigned", "role.unassigned"],
    ),
];

pub fn filter_options() -> Vec<FilterOption> {
    FILTERS
        .iter()
        .map(|(value, label, _)| FilterOption {
            value: (*value).to_owned(),
            label: (*label).to_owned(),
        })
        .collect()
}

/// Le filtre demandé s'il existe, sinon `all`.
pub fn known_filter(filter: Option<&str>) -> &'static str {
    FILTERS
        .iter()
        .find(|(value, _, _)| Some(*value) == filter)
        .map_or("all", |(value, _, _)| value)
}

fn text<'a>(value: &'a Option<Value>, key: &str) -> Option<&'a str> {
    value.as_ref()?.get(key)?.as_str()
}

/// La phrase d'une entrée : une clé écrite en entier par code (`scripts/i18n.ts` la retrouve).
fn describe(record: &AuditRecord) -> (&'static str, String) {
    let role = || {
        text(&record.after, "label")
            .or(text(&record.after, "role"))
            .unwrap_or("")
    };
    let removed = || {
        text(&record.before, "label")
            .or(text(&record.before, "role"))
            .unwrap_or("")
    };
    match record.code.as_str() {
        // Une valeur ne se traduit pas : un appareil inconnu prend sa propre phrase.
        "auth.login" => match device_of(record) {
            device if device.starts_with("users.") => ("login", "users.activity.login_unknown".to_owned()),
            device => ("login", message("users.activity.login", &[("device", &device)])),
        },
        "auth.login_failed" => ("security", "users.activity.login_failed".to_owned()),
        "auth.session_revoked" => ("security", "users.activity.session_revoked".to_owned()),
        "user.sessions_revoked" => ("security", "users.activity.sessions_revoked".to_owned()),
        "user.updated" => ("account", "users.activity.updated".to_owned()),
        "user.avatar_updated" => ("account", "users.activity.avatar_updated".to_owned()),
        "user.avatar_removed" => ("account", "users.activity.avatar_removed".to_owned()),
        "user.suspended" => ("account", "users.activity.suspended".to_owned()),
        "user.reactivated" => ("account", "users.activity.reactivated".to_owned()),
        "user.suspension_lifted" => ("account", "users.activity.suspension_lifted".to_owned()),
        "user.deactivated" => ("account", "users.activity.deactivated".to_owned()),
        "user.invited" => ("account", "users.activity.invited".to_owned()),
        "user.created" => ("account", "users.activity.created".to_owned()),
        "invitation.resent" => ("account", "users.activity.invitation_resent".to_owned()),
        "invitation.revoked" => ("account", "users.activity.invitation_revoked".to_owned()),
        "invitation.accepted" => ("account", "users.activity.invitation_accepted".to_owned()),
        "invitation.expired" => ("account", "users.activity.invitation_expired".to_owned()),
        "user.password_reset" => match text(&record.after, "method") {
            Some("temporary") => ("security", "users.activity.password_temporary".to_owned()),
            _ => ("security", "users.activity.password_reset".to_owned()),
        },
        "user.password_reset_sent" => ("security", "users.activity.password_link_sent".to_owned()),
        "user.password_changed" => match text(&record.after, "method") {
            Some("account") => ("security", "users.activity.password_updated".to_owned()),
            _ => ("security", "users.activity.password_changed".to_owned()),
        },
        "user.password_reset_requested" => ("security", "users.activity.password_reset_requested".to_owned()),
        "user.two_factor_enabled" => ("security", "users.activity.two_factor_enabled".to_owned()),
        "user.two_factor_disabled" => ("security", "users.activity.two_factor_disabled".to_owned()),
        "user.two_factor_reset" => ("security", "users.activity.two_factor_reset".to_owned()),
        "user.recovery_codes_regenerated" => ("security", "users.activity.recovery_codes_regenerated".to_owned()),
        "auth.recovery_code_used" => ("security", "users.activity.recovery_code_used".to_owned()),
        "user.impersonation_started" => ("security", "users.activity.impersonation_started".to_owned()),
        "user.impersonation_stopped" => ("security", "users.activity.impersonation_stopped".to_owned()),
        "role.assigned" => ("role", message("users.activity.role_assigned", &[("role", role())])),
        "role.unassigned" => (
            "role",
            message("users.activity.role_unassigned", &[("role", removed())]),
        ),
        code => ("account", message("users.activity.other", &[("code", code)])),
    }
}

/// L'appareil d'une connexion : le nom envoyé par le mobile, sinon le navigateur.
fn device_of(record: &AuditRecord) -> String {
    match text(&record.after, "client") {
        Some("web") | None => device_label(record.user_agent.as_deref()),
        Some(device) => device.to_owned(),
    }
}

async fn names(records: &[AuditRecord]) -> laravel::Result<HashMap<u64, String>> {
    let mut ids: Vec<u64> = records.iter().filter_map(|record| record.actor_id).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(User::query()
        .filter(User::id.is_in(&ids))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.name))
        .collect())
}

/// Les 20 dernières entrées du filtre, et leur nombre total.
pub async fn entries(log: &dyn AuditLog, user: &User, filter: &str) -> laravel::Result<(Vec<ActivityEntry>, u64)> {
    let codes = FILTERS
        .iter()
        .find(|(value, _, _)| *value == filter)
        .map_or(&[][..], |(_, _, codes)| codes);
    let (records, total) = log.about_user(user.id, codes, 20).await?;
    let names = names(&records).await?;
    let entries = records
        .iter()
        .map(|record| {
            let (kind, message) = describe(record);
            ActivityEntry {
                id: record.id,
                kind: kind.to_owned(),
                message,
                actor: record.actor_id.and_then(|id| names.get(&id).cloned()),
                at: record.occurred_at,
            }
        })
        .collect();
    Ok((entries, total))
}

/// Les 10 dernières tentatives de connexion (S23).
pub async fn login_history(log: &dyn AuditLog, user: &User) -> laravel::Result<Vec<LoginAttempt>> {
    let (records, _) = log.about_user(user.id, &LOGINS, 10).await?;
    let mfa = two_factor::is_enabled(user).await?;
    Ok(records
        .iter()
        .map(|record| {
            let success = record.code == "auth.login";
            LoginAttempt {
                at: record.occurred_at,
                device: device_of(record),
                ip_address: record.ip_address.clone(),
                city: mockup::city_of(record.ip_address.as_deref()).map(str::to_owned),
                success,
                mfa: success && mfa,
                reason: (!success).then(|| failure_reason(text(&record.after, "reason"))),
            }
        })
        .collect())
}

fn failure_reason(reason: Option<&str>) -> String {
    match reason {
        Some("suspended") => "users.sessions.failed_suspended",
        Some("deactivated") => "users.sessions.failed_deactivated",
        Some("invited") => "users.sessions.failed_invited",
        Some("two_factor") => "users.sessions.failed_two_factor",
        _ => "users.sessions.failed_password",
    }
    .to_owned()
}
