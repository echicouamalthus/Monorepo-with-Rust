//! S28 · Rôles et permissions : rôles attribués (M24, M25) et permissions effectives.

use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::CapabilityCatalog;
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::{assign_role, unassign_role};
use crate::modules::users::contracts::{AssignedRole, RoleChoice, UserFile, UsersRolesProps};
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::queries::user_file::{self, Tab};
use crate::modules::users::queries::{permission_grid, role_rights};
use crate::modules::users::validators::AssignRole;

/// `GET /admin/users/{user}/roles`
pub async fn index(
    Authenticated(me): Authenticated<User>,
    user: User,
    session: Session,
    catalog: Inject<CapabilityCatalog>,
) -> laravel::Result<Page> {
    me.authorize(UserPolicy::view, &user).await?;
    let file = user_file::build(&me, &user, Tab::Roles, Some(&session.id())).await?;
    Ok(contracts::render(roles_props(&user, file, &catalog).await?))
}

/// L'onglet Rôles et permissions (S28), ou « Mes permissions » de Mon profil (S60).
pub async fn roles_props(user: &User, file: UserFile, catalog: &CapabilityCatalog) -> laravel::Result<UsersRolesProps> {
    let mut assigned = user
        .roles()
        .joined()
        .query(|roles| roles.order_by(Role::label.asc()))
        .get()
        .await?;
    assigned.sort_by_key(|role| role.join.created_at);
    let mut authors = Vec::new();
    for role in &assigned {
        let by = match role.join.assigned_by {
            Some(id) => User::find(id).await?.map(|author| author.name),
            None => None,
        };
        authors.push(by);
    }
    let held: Vec<u64> = assigned.iter().map(|role| role.id).collect();
    // M24 ne propose ni les rôles déjà attribués ni le super administrateur (rôle système).
    let all = Role::query().order_by(Role::label.asc()).get().await?;
    let mut rights = role_rights::of(&all, catalog).await?;

    Ok(UsersRolesProps {
        file,
        assigned: assigned
            .iter()
            .zip(authors)
            .map(|(role, assigned_by)| AssignedRole {
                id: role.id,
                label: role.label.clone(),
                description: role.description.clone(),
                is_super: role.is_super,
                assigned_at: role.join.created_at,
                assigned_by,
                capabilities: rights.get(&role.id).cloned().unwrap_or_default(),
            })
            .collect(),
        role_options: all
            .iter()
            .filter(|role| !held.contains(&role.id) && !role.is_super)
            .map(|role| RoleChoice {
                id: role.id,
                label: role.label.clone(),
                description: role.description.clone(),
                capabilities: rights.remove(&role.id).unwrap_or_default(),
            })
            .collect(),
        capability_labels: role_rights::labels(catalog),
        grid: permission_grid::build(user, catalog).await?,
    })
}

/// `POST /admin/users/{user}/roles` : M24, un ou plusieurs rôles ; ceux déjà attribués sont ignorés.
pub async fn store(
    Authenticated(me): Authenticated<User>,
    user: User,
    form: ValidRequest<AssignRole>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let held: Vec<u64> = user.roles().get().await?.iter().map(|role| role.id).collect();
    let roles = Role::query()
        .filter(Role::id.is_in(&input.role_ids))
        .order_by(Role::label.asc())
        .get()
        .await?;
    let mut added = Vec::new();
    for role in roles.iter().filter(|role| !held.contains(&role.id)) {
        assign_role::handle(&me, &user, role, &origin).await?;
        added.push(role.label.as_str());
    }

    let status = match added.as_slice() {
        [] => "users.roles.already_assigned".to_owned(),
        [role] => message("users.roles.assigned", &[("role", *role), ("name", user.name.as_str())]),
        _ => message(
            "users.roles.assigned_many",
            &[
                ("count", added.len().to_string().as_str()),
                ("name", user.name.as_str()),
            ],
        ),
    };
    Ok(Redirect::back().with("status", status))
}

/// `DELETE /admin/users/{user}/roles/{role}` : M25.
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    user: User,
    role: Role,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(UserPolicy::assign_roles, &user).await?;
    unassign_role::handle(&me, &user, &role, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with(
        "status",
        message("users.roles.unassigned", &[("role", &role.label), ("name", &user.name)]),
    ))
}
