use laravel::container::Inject;
use laravel::inertia::Page;
use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::core::audit::AuditLog;
use crate::modules::core::authz::{CapabilityCatalog, GridAction};
use crate::modules::core::contracts;
use crate::modules::rbac::contracts::RolesCompareProps;
use crate::modules::rbac::policies::RolePolicy;
use crate::modules::rbac::queries::roles;
use crate::modules::rbac::validators::CompareRoles;

/// `GET /admin/roles/compare?a=…&b=…` (S42). Sans choix, les deux premiers rôles personnalisés.
pub async fn index(
    Authenticated(me): Authenticated<User>,
    catalog: Inject<CapabilityCatalog>,
    log: Inject<dyn AuditLog>,
    Query(query): Query<CompareRoles>,
) -> laravel::Result<Page> {
    me.authorize(RolePolicy::view, ()).await?;

    let all = roles::all_roles().await?;
    let summaries = roles::summaries(&all, &catalog, &*log).await?;
    let known = |value: &Option<String>| {
        value
            .as_deref()
            .and_then(|value| value.parse::<u64>().ok())
            .filter(|id| summaries.iter().any(|role| role.id == *id))
    };
    let mut custom = summaries.iter().filter(|role| !role.is_system).map(|role| role.id);
    let a = known(&query.a).or_else(|| custom.next());
    let b = known(&query.b).or_else(|| custom.find(|id| Some(*id) != a));

    Ok(contracts::render(RolesCompareProps {
        roles: summaries,
        columns: GridAction::COLUMNS.to_vec(),
        catalog: roles::catalog_entries(&catalog),
        a,
        b,
    }))
}
