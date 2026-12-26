//! La grille des permissions effectives (S28, D-111) : chaque droit du catalogue à sa place,
//! coché s'il est accordé par un des rôles du compte ; la portée la plus large l'emporte. Les
//! droits hors colonnes sont tous envoyés, avec leur état (cartes « Autres droits »).

use std::collections::HashMap;

use crate::modules::auth::{RoleCapability, User};
use crate::modules::core::authz::{CapabilityCatalog, GridAction};
use crate::modules::users::contracts::{GridCell, GridGroup, GridOther, GridResource, PermissionGrid};

fn rank(scope: &str) -> u8 {
    match scope {
        "all" => 3,
        "team" => 2,
        "own" => 1,
        _ => 0,
    }
}

pub async fn build(user: &User, catalog: &CapabilityCatalog) -> laravel::Result<PermissionGrid> {
    let roles = user.roles().get().await?;
    let is_super = roles.iter().any(|role| role.is_super);
    let role_ids: Vec<u64> = roles.iter().map(|role| role.id).collect();
    let mut granted: HashMap<String, String> = HashMap::new();
    if !role_ids.is_empty() {
        for row in RoleCapability::query()
            .filter(RoleCapability::role_id.is_in(&role_ids))
            .get()
            .await?
        {
            let wider = granted
                .get(&row.capability)
                .is_none_or(|scope| rank(&row.scope) > rank(scope));
            if wider {
                granted.insert(row.capability, row.scope);
            }
        }
    }
    let scope_of = |name: &str| -> Option<String> {
        if is_super {
            Some("all".to_owned())
        } else {
            granted.get(name).cloned()
        }
    };

    let mut groups: Vec<GridGroup> = Vec::new();
    for spec in catalog.specs() {
        if groups.last().is_none_or(|group| group.label != spec.group) {
            groups.push(GridGroup {
                label: spec.group.to_owned(),
                resources: Vec::new(),
            });
        }
        let Some(group) = groups.last_mut() else { continue };
        if group
            .resources
            .last()
            .is_none_or(|resource| resource.label != spec.resource)
        {
            group.resources.push(GridResource {
                label: spec.resource.to_owned(),
                hint: spec.resource_hint.to_owned(),
                cells: GridAction::COLUMNS
                    .iter()
                    .map(|action| GridCell {
                        action: *action,
                        granted: None,
                    })
                    .collect(),
                others: Vec::new(),
                scope: "none".to_owned(),
            });
        }
        let Some(resource) = group.resources.last_mut() else {
            continue;
        };
        let scope = scope_of(spec.name);
        if let Some(scope) = &scope
            && rank(scope) > rank(&resource.scope)
        {
            resource.scope = scope.clone();
        }
        match resource.cells.iter_mut().find(|cell| cell.action == spec.action) {
            Some(cell) => cell.granted = Some(cell.granted.unwrap_or(false) || scope.is_some()),
            None => resource.others.push(GridOther {
                label: spec.label.to_owned(),
                granted: scope.is_some(),
            }),
        }
    }

    Ok(PermissionGrid {
        columns: GridAction::COLUMNS.to_vec(),
        groups,
    })
}
