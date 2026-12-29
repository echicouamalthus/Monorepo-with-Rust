//! M29 « Attribuer un rôle ».

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::authz::user_reach;
use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::Capability;
use crate::modules::core::i18n::message;
use crate::modules::users::UsersCapability;
use crate::modules::users::actions::assign_role;
use crate::modules::users::validators::BulkAssignRole;

/// `POST /admin/users/bulk/roles` : les comptes qui ont déjà le rôle, ou hors de la portée de
/// `rbac.assign`, sont laissés tels quels.
pub async fn store(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<BulkAssignRole>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let role = Role::find_or_fail(input.role_id).await?;
    let users = User::query().filter(User::id.is_in(&input.user_ids)).get().await?;
    let reach = user_reach(&me, UsersCapability::AssignRoles.name()).await?;

    let mut done = 0;
    for user in &users {
        if !reach.contains(user.id) || user.roles().query().filter(Role::id.eq(role.id)).exists().await? {
            continue;
        }
        assign_role::handle(&me, user, &role, &origin).await?;
        done += 1;
    }

    let key = match done {
        0 => "users.bulk.nothing_done",
        1 => "users.bulk.roles_done_one",
        _ => "users.bulk.roles_done_many",
    };
    Ok(Redirect::back().with(
        "status",
        message(key, &[("count", done.to_string()), ("role", role.label.clone())]),
    ))
}
