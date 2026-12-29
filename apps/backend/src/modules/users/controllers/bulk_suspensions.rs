//! M29 « Suspendre ».

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::authz::user_reach;
use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::Capability;
use crate::modules::core::i18n::message;
use crate::modules::users::UsersCapability;
use crate::modules::users::actions::suspend_user;
use crate::modules::users::guards;
use crate::modules::users::validators::{BulkSuspendUsers, SuspendUser};

/// `POST /admin/users/bulk/suspensions` : son propre compte, les comptes non actifs et le
/// dernier super-administrateur actif sont laissés de côté (RG-08, RG-09).
pub async fn store(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<BulkSuspendUsers>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let users = User::query().filter(User::id.is_in(&input.user_ids)).get().await?;
    // Hors de la portée de `users.suspend` : laissé de côté comme un compte inéligible.
    let reach = user_reach(&me, UsersCapability::Suspend.name()).await?;

    let mut done = 0;
    for mut user in users {
        if !reach.contains(user.id)
            || user.id == me.id
            || user.status != UserStatus::Active
            || guards::is_last_active_super(&user).await?
        {
            continue;
        }
        let choice = SuspendUser {
            reason_id: input.reason_id,
            reactivation: input.reactivation.clone(),
            comment: None,
            notify: input.notify,
        };
        suspend_user::handle(&me, &mut user, choice, &origin).await?;
        done += 1;
    }

    let key = match done {
        0 => "users.bulk.nothing_done",
        1 => "users.bulk.suspended_one",
        _ => "users.bulk.suspended_many",
    };
    Ok(Redirect::back().with("status", message(key, &[("count", done.to_string())])))
}
