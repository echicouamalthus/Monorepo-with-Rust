use laravel::container::Inject;
use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::authz::user_can;
use crate::modules::auth::transformers::user_transformer;
use crate::modules::auth::{Role, User};
use crate::modules::core::audit::{AuditLog, Origin};
use crate::modules::core::authz::{Capability, CapabilityCatalog, GridAction};
use crate::modules::core::contracts::{self, PageOf};
use crate::modules::core::i18n::message;
use crate::modules::rbac::RbacCapability;
use crate::modules::rbac::actions::{create_role, delete_role, update_role};
use crate::modules::rbac::contracts::{RoleAbilities, RoleMember, RolesEditProps, RolesIndexProps};
use crate::modules::rbac::policies::RolePolicy;
use crate::modules::rbac::queries::roles;
use crate::modules::rbac::validators::{RoleFilters, StoreRole, UpdateRole};

const INDEX: &str = "/admin/roles";
/// Titulaires montrés dans la carte de l'éditeur ; le reste est compté (« +2 autres »).
const MEMBERS_SHOWN: u64 = 4;

async fn holder_ids(role: &Role) -> laravel::Result<Vec<u64>> {
    Ok(role.users().get().await?.into_iter().map(|user| user.id).collect())
}

fn edit_url(role: &Role) -> String {
    format!("/admin/roles/{}/edit", role.id)
}

/// `GET /admin/roles` (S40) : la page demandée, et tous les rôles pour M40 et les compteurs.
pub async fn index(
    Authenticated(me): Authenticated<User>,
    catalog: Inject<CapabilityCatalog>,
    log: Inject<dyn AuditLog>,
    Query(filters): Query<RoleFilters>,
) -> laravel::Result<Page> {
    me.authorize(RolePolicy::view, ()).await?;

    let kind = filters.kind.filter(|kind| kind == "system" || kind == "custom");
    let page = roles::page(filters.search.as_deref(), kind.as_deref().map(|kind| kind == "system")).await?;
    let all = roles::summaries(&roles::all_roles().await?, &catalog, &*log).await?;
    let rows = page
        .items()
        .iter()
        .filter_map(|role| all.iter().find(|summary| summary.id == role.id).cloned())
        .collect();
    let can_manage = user_can(&me, RbacCapability::Manage.name()).await?;
    let pending_access_requests = if can_manage {
        Some(crate::modules::rbac::queries::access_requests::counts().await?.0)
    } else {
        None
    };
    Ok(contracts::render(RolesIndexProps {
        roles: PageOf::with_data(&page, rows),
        all,
        search: filters.search,
        kind,
        catalog_size: catalog.all().len() as u64,
        can_manage,
        pending_access_requests,
    }))
}

/// `POST /admin/roles` (M40) : on arrive dans l'éditeur du nouveau rôle.
pub async fn store(Authenticated(me): Authenticated<User>, form: ValidRequest<StoreRole>) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let role = create_role::handle(input, &origin).await?;

    Ok(Redirect::to(edit_url(&role)).with("status", message("rbac.role.created", &[("name", &role.label)])))
}

/// `GET /admin/roles/{role}/edit` (S41) : en lecture seule sans `rbac.manage`, et pour
/// l'Administrateur (D-089).
pub async fn edit(
    Authenticated(me): Authenticated<User>,
    role: Role,
    catalog: Inject<CapabilityCatalog>,
    log: Inject<dyn AuditLog>,
) -> laravel::Result<Page> {
    me.authorize(RolePolicy::view, ()).await?;

    let all = roles::all_roles().await?;
    let mut summaries = roles::summaries(&all, &catalog, &*log).await?;
    let Some(index) = summaries.iter().position(|summary| summary.id == role.id) else {
        laravel::abort!(404);
    };
    let summary = summaries.remove(index);
    let members = User::query()
        .filter(User::id.is_in(&holder_ids(&role).await?))
        .order_by(User::name.asc())
        .limit(MEMBERS_SHOWN)
        .get()
        .await?
        .iter()
        .map(|user| {
            let shared = user_transformer::to_shared(user);
            RoleMember {
                id: shared.id,
                name: shared.name,
                email: shared.email,
                avatar_url: shared.avatar_url,
            }
        })
        .collect();
    // Les mêmes règles que `RolePolicy::update` et `RolePolicy::delete`.
    let manage = user_can(&me, RbacCapability::Manage.name()).await?;
    let delete_refusal = if !manage {
        Some("rbac.role.cannot_manage".to_owned())
    } else if role.is_system || role.is_super {
        Some("rbac.role.system_locked".to_owned())
    } else if summary.users_count > 0 {
        Some(message(
            "rbac.role.still_assigned_count",
            &[("count", &summary.users_count.to_string())],
        ))
    } else {
        None
    };

    Ok(contracts::render(RolesEditProps {
        role: summary,
        columns: GridAction::COLUMNS.to_vec(),
        catalog: roles::catalog_entries(&catalog),
        members,
        sources: summaries.into_iter().filter(|source| !source.is_super).collect(),
        can: RoleAbilities {
            manage,
            update: manage && !role.is_super,
            delete: delete_refusal.is_none(),
            delete_refusal,
        },
    }))
}

/// `PUT /admin/roles/{role}` (S41 « Enregistrer »)
pub async fn update(
    Authenticated(me): Authenticated<User>,
    mut role: Role,
    catalog: Inject<CapabilityCatalog>,
    form: ValidRequest<UpdateRole>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    update_role::handle(&mut role, input, &catalog, &origin).await?;

    Ok(Redirect::to(edit_url(&role)).with("status", message("rbac.role.updated", &[("name", &role.label)])))
}

/// `DELETE /admin/roles/{role}` (M43)
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    role: Role,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(RolePolicy::delete, &role).await?;

    let label = role.label.clone();
    delete_role::handle(role, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::to(INDEX).with("status", message("rbac.role.deleted", &[("name", &label)])))
}
