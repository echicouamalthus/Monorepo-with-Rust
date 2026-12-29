use std::collections::HashMap;

use laravel::pagination::Paginator;

use crate::modules::auth::User;
use crate::modules::core::contracts::PageOf;
use crate::modules::users::actions::update_avatar;
use crate::modules::users::contracts::{RoleBadge, UserRow};

/// Une ligne de la liste (`roles` doit être chargé) ; `teams` donne les équipes de chaque compte,
/// l'équipe affichée en premier.
pub fn to_list(user: &User, teams: &HashMap<u64, Vec<String>>) -> UserRow {
    let mut names = teams.get(&user.id).cloned().unwrap_or_default().into_iter();
    UserRow {
        id: user.id,
        name: user.name.clone(),
        email: user.email.clone(),
        avatar_url: update_avatar::url(user.avatar_path.as_deref()),
        roles: user
            .roles
            .iter()
            .map(|role| RoleBadge {
                id: role.id,
                label: role.label.clone(),
                is_super: role.is_super,
                is_system: role.is_system,
            })
            .collect(),
        team: names.next(),
        other_teams: names.collect(),
        status: user.status,
        last_login_at: user.last_login_at,
    }
}

pub fn to_page(users: &Paginator<User>, teams: &HashMap<u64, Vec<String>>) -> PageOf<UserRow> {
    PageOf::new(users, |user| to_list(user, teams))
}
