use std::collections::HashMap;

use serde_json::Value;

use crate::modules::auth::User;
use crate::modules::core::audit::{AuditLog, AuditRecord};
use crate::modules::teams::contracts::TeamActivity;

/// Lignes de « Activité récente » (S31).
const SHOWN: u64 = 3;

/// Ce qui arrive à l'équipe, et aux comptes de ses membres.
const TEAM_CODES: [&str; 7] = [
    "team.created",
    "team.updated",
    "team.default_role_changed",
    "team.lead_changed",
    "team.member_added",
    "team.member_removed",
    "team.deleted",
];
const MEMBER_CODES: [&str; 4] = ["user.invited", "user.suspended", "user.reactivated", "user.deactivated"];

fn phrase(code: &str) -> Option<&'static str> {
    Some(match code {
        "team.created" => "teams.activity.created",
        "team.updated" => "teams.activity.updated",
        "team.default_role_changed" => "teams.activity.default_role_changed",
        "team.lead_changed" => "teams.activity.lead_changed",
        "team.member_added" => "teams.activity.member_added",
        "team.member_removed" => "teams.activity.member_removed",
        "user.invited" => "teams.activity.invited",
        "user.suspended" => "teams.activity.suspended",
        "user.reactivated" => "teams.activity.reactivated",
        "user.deactivated" => "teams.activity.deactivated",
        _ => return None,
    })
}

fn text(value: &Option<Value>, key: &str) -> Option<String> {
    value.as_ref()?.get(key)?.as_str().map(str::to_owned)
}

pub async fn recent(log: &dyn AuditLog, team_id: u64, member_ids: &[u64]) -> laravel::Result<Vec<TeamActivity>> {
    let mut records = log.recent_about("team", &[team_id], &TEAM_CODES, SHOWN).await?;
    records.extend(log.recent_about("user", member_ids, &MEMBER_CODES, SHOWN).await?);
    records.sort_by_key(|record| std::cmp::Reverse((record.occurred_at, record.id)));
    records.truncate(SHOWN as usize);

    let mut ids: Vec<u64> = records.iter().filter_map(|record| record.actor_id).collect();
    ids.extend(
        records
            .iter()
            .filter(|record| record.target_type.as_deref() == Some("user"))
            .filter_map(|record| record.target_id),
    );
    let names: HashMap<u64, String> = if ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(&ids))
            .get()
            .await?
            .into_iter()
            .map(|user| (user.id, user.name))
            .collect()
    };
    Ok(records
        .into_iter()
        .filter_map(|record| activity(record, &names))
        .collect())
}

fn activity(record: AuditRecord, names: &HashMap<u64, String>) -> Option<TeamActivity> {
    let phrase = phrase(&record.code)?;
    let target = match record.target_type.as_deref() {
        Some("user") => record.target_id.and_then(|id| names.get(&id).cloned()),
        _ => text(&record.after, "member")
            .or_else(|| text(&record.before, "member"))
            .or_else(|| text(&record.after, "lead")),
    };
    Some(TeamActivity {
        id: record.id,
        phrase: phrase.to_owned(),
        actor: record.actor_id.and_then(|id| names.get(&id).cloned()),
        target,
        role: text(&record.after, "default_role"),
        at: record.occurred_at,
    })
}
