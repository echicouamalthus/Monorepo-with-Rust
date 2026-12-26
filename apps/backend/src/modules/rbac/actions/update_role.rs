use std::collections::HashSet;

use laravel::model::update;
use laravel::validation::invalid;
use serde_json::json;

use super::permissions;
use crate::modules::auth::Role;
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::{CapabilityCatalog, Scope};
use crate::modules::core::i18n::message;
use crate::modules::rbac::validators::UpdateRole;

/// S41 « Enregistrer » : les droits envoyés remplacent les anciens. Chaque portée doit être
/// admise par son droit (05 §4) ; un rôle système garde son nom (D-089).
pub async fn handle(
    role: &mut Role,
    input: UpdateRole,
    catalog: &CapabilityCatalog,
    origin: &Origin,
) -> laravel::Result<()> {
    let label = input.label.trim().to_owned();
    if role.is_system && label != role.label {
        invalid!(label => "rbac.role.system_name_locked");
    }
    let mut seen = HashSet::new();
    let mut granted: Vec<(String, Scope)> = Vec::new();
    for permission in &input.permissions {
        let Some(spec) = catalog.specs().iter().find(|spec| spec.name == permission.capability) else {
            invalid!(permissions => message("rbac.role.unknown_capability", &[("name", &permission.capability)]));
        };
        let scope = Scope::from_code(&permission.scope).filter(|scope| spec.scopes.contains(scope));
        let Some(scope) = scope else {
            invalid!(permissions => message("rbac.role.scope_refused", &[("name", &permission.capability)]));
        };
        if seen.insert(spec.name) {
            granted.push((spec.name.to_owned(), scope));
        }
    }
    let description = input
        .description
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    let previous: std::collections::HashMap<String, Scope> = permissions::of(role).await?.into_iter().collect();
    let (old_label, old_two_factor) = (role.label.clone(), role.requires_two_factor);

    update!(role {
        label: label.as_str(),
        description: description.as_deref(),
        requires_two_factor: input.requires_two_factor,
    })
    .await?;
    permissions::replace(role, &granted).await?;

    // S51 montre droit par droit ce qui a changé (« Factures · Approuver : Non → Oui »).
    let next: std::collections::HashMap<&str, Scope> =
        granted.iter().map(|(name, scope)| (name.as_str(), *scope)).collect();
    let code = |scope: Option<&Scope>| scope.map_or("none", |scope| scope.code());
    let mut rights_before = serde_json::Map::new();
    let mut rights_after = serde_json::Map::new();
    for spec in catalog.specs() {
        let (was, now) = (previous.get(spec.name), next.get(spec.name));
        if was != now {
            rights_before.insert(spec.name.to_owned(), json!(code(was)));
            rights_after.insert(spec.name.to_owned(), json!(code(now)));
        }
    }
    origin
        .entry("role.updated")
        .target("role", role.id)
        .before(json!({
            "label": old_label,
            "requires_two_factor": old_two_factor,
            "permissions": previous.len(),
            "rights": rights_before,
        }))
        .after(json!({
            "label": role.label,
            "requires_two_factor": role.requires_two_factor,
            "permissions": granted.len(),
            "rights": rights_after,
        }))
        .record()
        .await
}
