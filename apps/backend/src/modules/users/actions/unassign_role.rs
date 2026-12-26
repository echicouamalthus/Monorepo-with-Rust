use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::authz::super_admin_ids;
use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;

/// M25 : retire un rôle direct (`role.unassigned`). Refusé pour le dernier super-administrateur
/// actif (RG-08) et pour retirer son propre rôle d'administration (RG-09).
pub async fn handle(actor: &User, target: &User, role: &Role, origin: &Origin) -> laravel::Result<()> {
    if role.is_super {
        if actor.id == target.id {
            invalid!(user => "users.roles.cannot_remove_own_admin");
        }
        if super_admin_ids().await? == [target.id] {
            invalid!(user => "users.roles.last_super_admin");
        }
    }
    if target.roles().detach(role).await? == 0 {
        invalid!(user => "users.roles.not_assigned");
    }
    origin
        .entry("role.unassigned")
        .target("user", target.id)
        .before(json!({ "role": role.name, "label": role.label }))
        .record()
        .await
}
