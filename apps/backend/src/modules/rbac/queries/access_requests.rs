//! Les demandes d'accès telles que les montre S43 : onglets, recherche, filtre « Module ».

use std::collections::HashMap;

use laravel::pagination::Paginator;

use crate::modules::auth::{Role, User};
use crate::modules::core::authz::{CapabilityCatalog, CapabilitySpec, GridAction};
use crate::modules::rbac::actions::access_requests::grantable_roles;
use crate::modules::rbac::contracts::{
    AccessRequestRow, AccessResourceOption, GrantableRole, RequestedRight, RoleMember,
};
use crate::modules::rbac::models::AccessRequest;

pub const PER_PAGE: u64 = 15;

fn column_label(action: GridAction) -> Option<&'static str> {
    Some(match action {
        GridAction::View => "users.grid_column.view",
        GridAction::Create => "users.grid_column.create",
        GridAction::Update => "users.grid_column.update",
        GridAction::Delete => "users.grid_column.delete",
        GridAction::Export => "users.grid_column.export",
        GridAction::Approve => "users.grid_column.approve",
        GridAction::Other => return None,
    })
}

fn right(spec: &CapabilitySpec) -> RequestedRight {
    RequestedRight {
        resource: spec.resource.to_owned(),
        action: column_label(spec.action).unwrap_or(spec.label).to_owned(),
        code: spec.name.to_owned(),
    }
}

/// `pending` : les demandes en attente, les plus anciennes d'abord ; `handled` : les autres,
/// les plus récemment traitées d'abord.
pub async fn page(
    tab: &str,
    search: Option<&str>,
    resource: Option<&str>,
    catalog: &CapabilityCatalog,
) -> laravel::Result<Paginator<AccessRequest>> {
    let mut query = if tab == "handled" {
        AccessRequest::query()
            .filter(AccessRequest::status.ne("sent"))
            .order_by(AccessRequest::handled_at.desc())
    } else {
        AccessRequest::query()
            .filter(AccessRequest::status.eq("sent"))
            .order_by(AccessRequest::created_at.asc())
    };
    if let Some(search) = search.map(str::trim).filter(|search| !search.is_empty()) {
        let people: Vec<u64> = User::query()
            .filter(User::name.contains(search) | User::email.contains(search))
            .get()
            .await?
            .into_iter()
            .map(|user| user.id)
            .collect();
        query = query.filter(AccessRequest::user_id.is_in(&people) | AccessRequest::capability.contains(search));
    }
    if let Some(resource) = resource.filter(|resource| !resource.is_empty()) {
        let names: Vec<String> = catalog
            .specs()
            .iter()
            .filter(|spec| spec.resource == resource)
            .map(|spec| spec.name.to_owned())
            .collect();
        query = query.filter(AccessRequest::capability.is_in(&names));
    }
    Ok(query
        .order_by(AccessRequest::id.asc())
        .paginate(PER_PAGE)
        .await?
        .with_query_string())
}

pub async fn counts() -> laravel::Result<(u64, u64)> {
    let pending = AccessRequest::query()
        .filter(AccessRequest::status.eq("sent"))
        .count()
        .await?;
    let handled = AccessRequest::query()
        .filter(AccessRequest::status.ne("sent"))
        .count()
        .await?;
    Ok((pending, handled))
}

/// « Module : Tous », puis les ressources des droits déjà demandés.
pub async fn resource_options(catalog: &CapabilityCatalog) -> laravel::Result<Vec<AccessResourceOption>> {
    let requested: Vec<String> = AccessRequest::query()
        .get()
        .await?
        .into_iter()
        .filter_map(|request| request.capability)
        .collect();
    let mut options = vec![AccessResourceOption {
        value: String::new(),
        label: "rbac.access.all_resources".to_owned(),
    }];
    for spec in catalog.specs() {
        if requested.iter().any(|name| name == spec.name) && !options.iter().any(|option| option.value == spec.resource)
        {
            options.push(AccessResourceOption {
                value: spec.resource.to_owned(),
                label: spec.resource.to_owned(),
            });
        }
    }
    Ok(options)
}

/// Les lignes de la page, avec ce qu'il faut à M45.
pub async fn rows(requests: &[AccessRequest], catalog: &CapabilityCatalog) -> laravel::Result<Vec<AccessRequestRow>> {
    let mut ids: Vec<u64> = requests.iter().map(|request| request.user_id).collect();
    ids.extend(requests.iter().filter_map(|request| request.handled_by));
    ids.sort_unstable();
    ids.dedup();
    let users: HashMap<u64, User> = if ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(&ids))
            .get()
            .await?
            .into_iter()
            .map(|user| (user.id, user))
            .collect()
    };
    let role_ids: Vec<u64> = requests.iter().filter_map(|request| request.granted_role_id).collect();
    let granted: HashMap<u64, String> = if role_ids.is_empty() {
        HashMap::new()
    } else {
        Role::query()
            .filter(Role::id.is_in(&role_ids))
            .get()
            .await?
            .into_iter()
            .map(|role| (role.id, role.label))
            .collect()
    };

    let mut rows = Vec::with_capacity(requests.len());
    for request in requests {
        let Some(requester) = users.get(&request.user_id) else {
            continue;
        };
        let roles = requester
            .roles()
            .get()
            .await?
            .into_iter()
            .map(|role| role.label)
            .collect();
        let spec = request
            .capability
            .as_deref()
            .and_then(|name| catalog.specs().iter().find(|spec| spec.name == name));
        let grantable = match (&request.capability, request.status.as_str()) {
            (Some(capability), "sent") => grantable_roles(capability)
                .await?
                .into_iter()
                .map(|(role, permissions)| GrantableRole {
                    id: role.id,
                    label: role.label,
                    permissions,
                })
                .collect(),
            _ => Vec::new(),
        };
        rows.push(AccessRequestRow {
            id: request.id,
            requester: RoleMember {
                id: requester.id,
                name: requester.name.clone(),
                email: requester.email.clone(),
                avatar_url: requester.avatar_path.as_ref().map(|path| format!("/storage/{path}")),
            },
            right: spec.map(right),
            screen: request
                .screen
                .as_deref()
                .map(|screen| screen.split('|').map(str::to_owned).collect())
                .unwrap_or_default(),
            message: request.message.clone(),
            roles,
            received_at: request.created_at,
            status: request.status.clone(),
            handled_by: request
                .handled_by
                .and_then(|id| users.get(&id))
                .map(|user| user.name.clone()),
            handled_at: request.handled_at,
            granted_role: request.granted_role_id.and_then(|id| granted.get(&id).cloned()),
            response_message: request.response_message.clone(),
            grantable,
        });
    }
    Ok(rows)
}
