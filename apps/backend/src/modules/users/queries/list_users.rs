use laravel::pagination::Paginator;

use crate::modules::auth::{Role, User, UserStatus};

pub const PER_PAGE: u64 = 15;

/// Utilisateurs triés par nom, avec leurs rôles. `search` porte sur le nom ou l'email,
/// `roles` garde les titulaires d'au moins un de ces rôles, `statuses` les comptes dans l'un de
/// ces statuts (vide : tous).
pub async fn handle(search: Option<&str>, roles: &[u64], statuses: &[UserStatus]) -> laravel::Result<Paginator<User>> {
    let mut query = User::query()
        .with(User::roles)
        .order_by(User::name.asc())
        .order_by(User::id.asc());
    if let Some(search) = search.map(str::trim).filter(|search| !search.is_empty()) {
        query = query.filter(User::name.contains(search) | User::email.contains(search));
    }
    if !roles.is_empty() {
        query = query.has_where(User::roles, Role::id.is_in(roles));
    }
    if !statuses.is_empty() {
        query = query.filter(User::status.is_in(statuses));
    }

    Ok(query.paginate(PER_PAGE).await?.with_query_string())
}
