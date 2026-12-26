//! Les rôles tels que les montrent S40, S41 et S42 : droits et portées, titulaires, dernière
//! modification (lue dans le journal, D-061).

use std::collections::HashMap;

use laravel::pagination::Paginator;

use crate::modules::auth::{Role, RoleCapability, User};
use crate::modules::core::audit::AuditLog;
use crate::modules::core::authz::{CapabilityCatalog, Scope};
use crate::modules::rbac::contracts::{CatalogEntry, Permission, RoleSummary};

/// Les codes qui comptent comme une modification du rôle.
pub const CHANGES: [&str; 3] = ["role.created", "role.duplicated", "role.updated"];

pub fn catalog_entries(catalog: &CapabilityCatalog) -> Vec<CatalogEntry> {
    catalog
        .specs()
        .iter()
        .map(|spec| CatalogEntry {
            name: spec.name.to_owned(),
            group: spec.group.to_owned(),
            resource: spec.resource.to_owned(),
            resource_hint: spec.resource_hint.to_owned(),
            object: spec.object.to_owned(),
            action: spec.action,
            label: spec.label.to_owned(),
            scopes: spec.scopes.to_vec(),
        })
        .collect()
}

/// Tous les rôles avec leur nombre de titulaires : les rôles système d'abord, puis dans
/// l'ordre de création (celui de la maquette).
pub async fn all_roles() -> laravel::Result<Vec<Role>> {
    Role::query()
        .with_count(Role::users)
        .order_by(Role::is_system.desc())
        .order_by(Role::id.asc())
        .get()
        .await
}

/// Rôles par page dans la liste S40.
pub const PER_PAGE: u64 = 15;

/// La page de S40 dans l'ordre de [`all_roles`] : `search` porte sur le nom et la description,
/// `system` garde les rôles système (`Some(true)`) ou personnalisés (`Some(false)`).
pub async fn page(search: Option<&str>, system: Option<bool>) -> laravel::Result<Paginator<Role>> {
    let mut query = Role::query().order_by(Role::is_system.desc()).order_by(Role::id.asc());
    if let Some(search) = search.map(str::trim).filter(|search| !search.is_empty()) {
        query = query.filter(Role::label.contains(search) | Role::description.contains(search));
    }
    if let Some(system) = system {
        query = query.filter(Role::is_system.eq(system));
    }
    Ok(query.paginate(PER_PAGE).await?.with_query_string())
}

/// Les droits de chaque rôle, dans l'ordre du catalogue ; ceux qu'aucun module ne déclare
/// plus sont ignorés.
async fn permissions_of(roles: &[Role], catalog: &CapabilityCatalog) -> laravel::Result<HashMap<u64, Vec<Permission>>> {
    let ids: Vec<u64> = roles.iter().filter(|role| !role.is_super).map(|role| role.id).collect();
    let mut granted: HashMap<u64, HashMap<String, Scope>> = HashMap::new();
    if !ids.is_empty() {
        for row in RoleCapability::query()
            .filter(RoleCapability::role_id.is_in(&ids))
            .get()
            .await?
        {
            let scope = Scope::from_code(&row.scope).unwrap_or(Scope::All);
            granted.entry(row.role_id).or_default().insert(row.capability, scope);
        }
    }
    Ok(roles
        .iter()
        .map(|role| {
            let mine = granted.remove(&role.id).unwrap_or_default();
            let permissions = catalog
                .specs()
                .iter()
                .filter_map(|spec| {
                    let scope = if role.is_super {
                        Some(Scope::All)
                    } else {
                        mine.get(spec.name).copied()
                    };
                    scope.map(|scope| Permission {
                        capability: spec.name.to_owned(),
                        scope,
                    })
                })
                .collect();
            (role.id, permissions)
        })
        .collect())
}

/// `roles` doivent venir de [`all_roles`] (nombre de titulaires chargé).
pub async fn summaries(
    roles: &[Role],
    catalog: &CapabilityCatalog,
    log: &dyn AuditLog,
) -> laravel::Result<Vec<RoleSummary>> {
    let mut permissions = permissions_of(roles, catalog).await?;
    let ids: Vec<u64> = roles.iter().map(|role| role.id).collect();
    let changes = log.latest_about("role", &ids, &CHANGES).await?;
    let actor_ids: Vec<u64> = changes.iter().filter_map(|change| change.actor_id).collect();
    let names: HashMap<u64, String> = if actor_ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(&actor_ids))
            .get()
            .await?
            .into_iter()
            .map(|user| (user.id, user.name))
            .collect()
    };

    Ok(roles
        .iter()
        .map(|role| {
            let change = changes.iter().find(|change| change.target_id == Some(role.id));
            RoleSummary {
                id: role.id,
                name: role.name.clone(),
                label: role.label.clone(),
                description: role.description.clone(),
                is_super: role.is_super,
                is_system: role.is_system,
                requires_two_factor: role.requires_two_factor,
                users_count: role.users.count(),
                permissions: permissions.remove(&role.id).unwrap_or_default(),
                updated_at: change.map(|change| change.occurred_at).or(role.created_at),
                updated_by: change
                    .and_then(|change| change.actor_id)
                    .and_then(|id| names.get(&id).cloned()),
            }
        })
        .collect())
}
