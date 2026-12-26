//! M29 : actions groupées sur la sélection de S20.

use crate::modules::auth::{Role, User};
use crate::modules::settings::ReferenceValue;
use crate::modules::users::policies::UserPolicy;

/// « Attribuer un rôle » : le rôle s'ajoute aux rôles actuels de chaque compte.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(UserPolicy::assign_roles_any))]
pub struct BulkAssignRole {
    #[validate(
        bail,
        required.message("users.bulk.selection_required"),
        max_items(500).message("core.validation.max_items?max=:max"),
        each(exists(User::id).message("core.validation.exists"))
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub user_ids: Vec<u64>,
    #[validate(
        required.message("users.bulk.role_required"),
        exists(Role::id).message("core.validation.exists"),
        label = "rôle"
    )]
    #[specta(type = specta_typescript::Number)]
    pub role_id: u64,
}

/// « Suspendre » : les choix de M21, pour chaque compte actif de la sélection.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(UserPolicy::suspend_any))]
pub struct BulkSuspendUsers {
    #[validate(
        bail,
        required.message("users.bulk.selection_required"),
        max_items(500).message("core.validation.max_items?max=:max"),
        each(exists(User::id).message("core.validation.exists"))
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub user_ids: Vec<u64>,
    #[validate(
        required.message("core.validation.required"),
        exists(ReferenceValue::id).message("core.validation.exists"),
        label = "motif"
    )]
    #[specta(type = specta_typescript::Number)]
    pub reason_id: u64,
    #[validate(
        required.message("core.validation.required"),
        one_of("manual", "days_7", "days_30", "days_90").message("core.validation.one_of")
    )]
    pub reactivation: String,
    #[serde(default)]
    pub notify: bool,
}

/// « Désactiver » (D-085) : motif de départ obligatoire.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(UserPolicy::suspend_any))]
pub struct BulkDeactivateUsers {
    #[validate(
        bail,
        required.message("users.bulk.selection_required"),
        max_items(500).message("core.validation.max_items?max=:max"),
        each(exists(User::id).message("core.validation.exists"))
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub user_ids: Vec<u64>,
    #[validate(
        required.message("core.validation.required"),
        exists(ReferenceValue::id).message("core.validation.exists"),
        label = "motif"
    )]
    #[specta(type = specta_typescript::Number)]
    pub reason_id: u64,
}
