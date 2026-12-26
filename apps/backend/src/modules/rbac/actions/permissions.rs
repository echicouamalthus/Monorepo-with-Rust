use laravel::model::row;

use crate::modules::auth::{Role, RoleCapability};
use crate::modules::core::authz::Scope;

/// Remplace tous les droits du rôle par `granted` (droit, portée).
pub async fn replace(role: &Role, granted: &[(String, Scope)]) -> laravel::Result<()> {
    role.capabilities().delete().await?;
    if granted.is_empty() {
        return Ok(());
    }
    let rows: Vec<_> = granted
        .iter()
        .map(|(capability, scope)| {
            row!(RoleCapability {
                role_id: role.id,
                capability: capability.as_str(),
                scope: scope.code()
            })
        })
        .collect();
    RoleCapability::upsert(
        rows,
        (RoleCapability::role_id, RoleCapability::capability),
        [RoleCapability::scope],
    )
    .await?;
    Ok(())
}

/// Les droits stockés d'un rôle (vide pour un rôle super, qui les a tous sans les stocker).
pub async fn of(role: &Role) -> laravel::Result<Vec<(String, Scope)>> {
    Ok(role
        .capabilities()
        .get()
        .await?
        .into_iter()
        .map(|granted| {
            let scope = Scope::from_code(&granted.scope).unwrap_or(Scope::All);
            (granted.capability, scope)
        })
        .collect())
}

/// Le nom technique (`role.name`, unique) tiré du nom affiché : « Comptable fournisseurs »
/// → `comptable-fournisseurs`, suffixé `-2`, `-3`… s'il est pris.
pub async fn technical_name(label: &str) -> laravel::Result<String> {
    let mut base = String::new();
    for character in label.to_lowercase().chars() {
        let folded = match character {
            'à' | 'â' | 'ä' | 'á' => 'a',
            'ç' => 'c',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ÿ' => 'y',
            other => other,
        };
        if folded.is_ascii_alphanumeric() {
            base.push(folded);
        } else if !base.ends_with('-') && !base.is_empty() {
            base.push('-');
        }
    }
    let base = match base.trim_end_matches('-') {
        "" => "role".to_owned(),
        trimmed => trimmed.chars().take(40).collect(),
    };
    let mut candidate = base.clone();
    let mut suffix = 2;
    while Role::query().filter(Role::name.eq(&candidate)).first().await?.is_some() {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
    Ok(candidate)
}
