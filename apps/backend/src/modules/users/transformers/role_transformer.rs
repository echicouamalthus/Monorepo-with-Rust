use crate::modules::auth::Role;
use crate::modules::users::contracts::RoleOption;

/// Pour les cases à cocher du formulaire utilisateur.
pub fn to_option(role: &Role) -> RoleOption {
    RoleOption {
        id: role.id,
        name: role.name.clone(),
        label: role.label.clone(),
        description: role.description.clone(),
        is_super: role.is_super,
    }
}
