use laravel::model::create;
use serde_json::json;

use super::permissions;
use crate::modules::auth::Role;
use crate::modules::core::audit::Origin;
use crate::modules::rbac::validators::DuplicateRole;

/// M41 : droits et portées copiés, la description si demandé, aucun titulaire.
pub async fn handle(source: &Role, input: DuplicateRole, origin: &Origin) -> laravel::Result<Role> {
    let name = permissions::technical_name(&input.label).await?;
    let description = if input.copy_description {
        source.description.as_deref()
    } else {
        None
    };
    let copy = create!(Role {
        name: &name,
        label: input.label.trim(),
        description: description,
        is_super: false,
    })
    .await?;
    permissions::replace(&copy, &permissions::of(source).await?).await?;

    origin
        .entry("role.duplicated")
        .target("role", copy.id)
        .after(json!({ "label": copy.label, "source": source.label }))
        .record()
        .await?;
    Ok(copy)
}
