use serde_json::json;

use crate::modules::auth::Role;
use crate::modules::core::audit::Origin;

/// M43, une fois les refus passés (`RolePolicy::delete`).
pub async fn handle(role: Role, origin: &Origin) -> laravel::Result<()> {
    let (id, label) = (role.id, role.label.clone());
    role.delete().await?;
    origin
        .entry("role.deleted")
        .target("role", id)
        .before(json!({ "label": label }))
        .record()
        .await
}
