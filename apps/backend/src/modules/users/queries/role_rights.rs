//! Les droits de chaque rôle, pour dire ce qu'un ajout ou un retrait change (M24, M25, équipe).

use std::collections::{BTreeSet, HashMap};

use crate::modules::auth::{Role, RoleCapability};
use crate::modules::core::authz::CapabilityCatalog;
use crate::modules::users::contracts::CapabilityLabel;

/// Les droits de chaque rôle par id ; un super administrateur a tout le catalogue.
pub async fn of(roles: &[Role], catalog: &CapabilityCatalog) -> laravel::Result<HashMap<u64, Vec<String>>> {
    let ids: Vec<u64> = roles.iter().map(|role| role.id).collect();
    let mut rights: HashMap<u64, BTreeSet<String>> = HashMap::new();
    if !ids.is_empty() {
        for row in RoleCapability::query()
            .filter(RoleCapability::role_id.is_in(&ids))
            .get()
            .await?
        {
            rights.entry(row.role_id).or_default().insert(row.capability);
        }
    }
    Ok(roles
        .iter()
        .map(|role| {
            let list = if role.is_super {
                catalog.all().iter().map(|name| (*name).to_owned()).collect()
            } else {
                rights.remove(&role.id).unwrap_or_default().into_iter().collect()
            };
            (role.id, list)
        })
        .collect())
}

/// Le nom affichable de chaque droit du catalogue : ressource et colonne de la grille (D-111).
pub fn labels(catalog: &CapabilityCatalog) -> Vec<CapabilityLabel> {
    catalog
        .specs()
        .iter()
        .map(|spec| CapabilityLabel {
            name: spec.name.to_owned(),
            resource: spec.resource.to_owned(),
            action: spec.action,
            label: spec.label.to_owned(),
        })
        .collect()
}
