use laravel::pagination::Paginator;

use crate::modules::auth::{Role, User, UserStatus};
use crate::modules::core::authz::Reach;
use crate::modules::teams::models::TeamMember;

pub const PER_PAGE: u64 = 15;

/// Utilisateurs de `reach` (portée de `users.view`) triés par nom, avec leurs rôles. `search` porte sur le nom ou l'email,
/// `roles` garde les titulaires d'au moins un de ces rôles, `statuses` les comptes dans l'un de
/// ces statuts, `teams` les membres d'au moins une de ces équipes (vide : tous).
pub async fn handle(
    reach: &Reach,
    search: Option<&str>,
    roles: &[u64],
    statuses: &[UserStatus],
    teams: &[u64],
) -> laravel::Result<Paginator<User>> {
    let mut query = User::query()
        .with(User::roles)
        .order_by(User::name.asc())
        .order_by(User::id.asc());
    if let Some(ids) = reach.ids() {
        query = query.filter(User::id.is_in(ids));
    }
    if let Some(search) = search.map(str::trim).filter(|search| !search.is_empty()) {
        query = query.filter(User::name.contains(search) | User::email.contains(search));
    }
    if !roles.is_empty() {
        query = query.has_where(User::roles, Role::id.is_in(roles));
    }
    if !statuses.is_empty() {
        query = query.filter(User::status.is_in(statuses));
    }
    if !teams.is_empty() {
        let members: Vec<u64> = TeamMember::query()
            .filter(TeamMember::team_id.is_in(teams))
            .get()
            .await?
            .into_iter()
            .map(|member| member.user_id)
            .collect();
        query = query.filter(User::id.is_in(&members));
    }

    Ok(query.paginate(PER_PAGE).await?.with_query_string())
}
