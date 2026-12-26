use laravel::pagination::Paginator;

use crate::modules::auth::User;
use crate::modules::core::contracts::PageOf;
use crate::modules::users::actions::update_avatar;
use crate::modules::users::contracts::{RoleBadge, UserRow};
use crate::modules::users::mockup;

/// Une ligne de la liste (`roles` doit être chargé).
pub fn to_list(user: &User) -> UserRow {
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
        team: mockup::team_of(&user.email).map(str::to_owned),
        status: user.status,
        last_login_at: user.last_login_at,
    }
}

pub fn to_page(users: &Paginator<User>) -> PageOf<UserRow> {
    PageOf::new(users, to_list)
}
