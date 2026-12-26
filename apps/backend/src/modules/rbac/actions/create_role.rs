use laravel::model::create;
use laravel::validation::invalid;
use serde_json::json;

use super::permissions;
use crate::modules::auth::Role;
use crate::modules::core::audit::Origin;
use crate::modules::rbac::validators::StoreRole;

/// M40 : un rôle personnalisé, vide ou avec les droits et portées d'un rôle existant (un
/// rôle super ne se copie pas : il n'a rien de stocké).
pub async fn handle(input: StoreRole, origin: &Origin) -> laravel::Result<Role> {
    let source = match input.source_role_id {
        Some(id) => match Role::find(id).await? {
            Some(source) if !source.is_super => Some(source),
            _ => invalid!(source_role_id => "rbac.role.source_unknown"),
        },
        None => None,
    };
    let description = input
        .description
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let name = permissions::technical_name(&input.label).await?;

    let role = create!(Role {
        name: &name,
        label: input.label.trim(),
        description: description,
        is_super: false,
    })
    .await?;
    if let Some(source) = &source {
        permissions::replace(&role, &permissions::of(source).await?).await?;
    }

    origin
        .entry("role.created")
        .target("role", role.id)
        .after(json!({ "label": role.label, "source": source.as_ref().map(|source| &source.label) }))
        .record()
        .await?;
    Ok(role)
}
