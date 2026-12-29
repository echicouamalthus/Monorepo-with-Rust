//! Ce que les autres modules lisent des équipes d'un compte (02 §4.2 : `users` importe `teams`).
//! Seules les équipes actives comptent, comme pour les droits hérités (D-123).

use std::collections::HashMap;

use crate::modules::auth::Role;
use crate::modules::core::authz::Reach;
use crate::modules::teams::models::{Team, TeamMember};

/// Une équipe d'un compte et sa place dedans.
pub struct Membership {
    pub team: Team,
    pub member: TeamMember,
    /// Le nombre de membres de l'équipe.
    pub size: u64,
    /// Le libellé de son rôle par défaut, hérité par ses membres.
    pub default_role: Option<String>,
}

/// Les équipes actives, par nom.
pub async fn active() -> laravel::Result<Vec<Team>> {
    Team::query()
        .filter(Team::active.eq(true))
        .order_by(Team::name.asc())
        .get()
        .await
}

/// Le nombre d'équipes de `reach` (« 7 équipes » de S20).
pub async fn count(reach: &Reach) -> laravel::Result<u64> {
    match reach.ids() {
        Some(ids) => Team::query().filter(Team::id.is_in(ids)).count().await,
        None => Team::query().count().await,
    }
}

/// Le nombre de membres de chaque équipe de `team_ids`.
pub async fn sizes(team_ids: &[u64]) -> laravel::Result<HashMap<u64, u64>> {
    let mut sizes = HashMap::new();
    if team_ids.is_empty() {
        return Ok(sizes);
    }
    for member in TeamMember::query()
        .filter(TeamMember::team_id.is_in(team_ids))
        .get()
        .await?
    {
        *sizes.entry(member.team_id).or_insert(0) += 1;
    }
    Ok(sizes)
}

/// Les appartenances aux équipes actives de `user_ids`, l'équipe affichée en premier pour chaque
/// compte : celle qu'il dirige, sinon la plus ancienne.
async fn of_users(user_ids: &[u64]) -> laravel::Result<Vec<(TeamMember, Team)>> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let members = TeamMember::query()
        .filter(TeamMember::user_id.is_in(user_ids))
        .order_by(TeamMember::created_at.asc())
        .order_by(TeamMember::id.asc())
        .get()
        .await?;
    let team_ids: Vec<u64> = members.iter().map(|member| member.team_id).collect();
    if team_ids.is_empty() {
        return Ok(Vec::new());
    }
    let teams: HashMap<u64, Team> = Team::query()
        .filter(Team::id.is_in(&team_ids) & Team::active.eq(true))
        .get()
        .await?
        .into_iter()
        .map(|team| (team.id, team))
        .collect();
    let mut found: Vec<(TeamMember, Team)> = members
        .into_iter()
        .filter_map(|member| teams.get(&member.team_id).cloned().map(|team| (member, team)))
        .collect();
    // Tri stable : à rang égal, l'ordre d'arrivée reste.
    found.sort_by_key(|(member, _)| !member.is_lead);
    Ok(found)
}

/// Les noms des équipes actives de chaque compte de `user_ids`, l'équipe affichée en premier
/// (colonne « Équipe » de S20 et son « +N »).
pub async fn names(user_ids: &[u64]) -> laravel::Result<HashMap<u64, Vec<String>>> {
    let mut names: HashMap<u64, Vec<String>> = HashMap::new();
    for (member, team) in of_users(user_ids).await? {
        names.entry(member.user_id).or_default().push(team.name);
    }
    Ok(names)
}

/// Le nom de l'équipe affichée pour chaque compte de `user_ids` (Ctrl K, menu du compte).
pub async fn shown_names(user_ids: &[u64]) -> laravel::Result<HashMap<u64, String>> {
    Ok(names(user_ids)
        .await?
        .into_iter()
        .filter_map(|(id, names)| names.into_iter().next().map(|name| (id, name)))
        .collect())
}

/// Les équipes actives d'un compte, celle affichée en premier.
pub async fn of(user_id: u64) -> laravel::Result<Vec<Membership>> {
    let found = of_users(&[user_id]).await?;
    let team_ids: Vec<u64> = found.iter().map(|(_, team)| team.id).collect();
    let sizes = sizes(&team_ids).await?;
    let role_ids: Vec<u64> = found.iter().filter_map(|(_, team)| team.default_role_id).collect();
    let roles: HashMap<u64, String> = if role_ids.is_empty() {
        HashMap::new()
    } else {
        Role::query()
            .filter(Role::id.is_in(&role_ids))
            .get()
            .await?
            .into_iter()
            .map(|role| (role.id, role.label))
            .collect()
    };
    Ok(found
        .into_iter()
        .map(|(member, team)| Membership {
            size: sizes.get(&team.id).copied().unwrap_or(0),
            default_role: team.default_role_id.and_then(|id| roles.get(&id).cloned()),
            team,
            member,
        })
        .collect())
}
