use laravel::model::joined;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::{Role, RoleAssignment, User};
use crate::modules::core::audit::Origin;

/// M24 : ajoute un rôle direct, avec son auteur et sa date (`role.assigned`).
pub async fn handle(actor: &User, target: &User, role: &Role, origin: &Origin) -> laravel::Result<()> {
    if target.roles().query().filter(Role::id.eq(role.id)).exists().await? {
        invalid!(role_id => "users.roles.already_assigned");
    }
    target
        .roles()
        .attach((
            role,
            joined!(RoleAssignment {
                assigned_by: Some(actor.id),
                created_at: Some(laravel::now().timestamp()),
            }),
        ))
        .await?;
    origin
        .entry("role.assigned")
        .target("user", target.id)
        .after(json!({ "role": role.name, "label": role.label }))
        .record()
        .await
}
