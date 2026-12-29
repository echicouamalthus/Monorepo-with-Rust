//! M29 « Désactiver » (D-085).

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::authz::user_reach;
use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::Capability;
use crate::modules::core::i18n::message;
use crate::modules::users::UsersCapability;
use crate::modules::users::actions::deactivate_user;
use crate::modules::users::guards;
use crate::modules::users::validators::BulkDeactivateUsers;

/// `POST /admin/users/bulk/deactivations` : son propre compte (exclu, D-085), les comptes ni
/// actifs ni suspendus et le dernier super-administrateur actif sont laissés de côté.
pub async fn store(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<BulkDeactivateUsers>,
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
            || !matches!(user.status, UserStatus::Active | UserStatus::Suspended)
            || guards::is_last_active_super(&user).await?
        {
            continue;
        }
        deactivate_user::handle(&me, &mut user, input.reason_id, None, &origin).await?;
        done += 1;
    }

    let key = match done {
        0 => "users.bulk.nothing_done",
        1 => "users.bulk.deactivated_one",
        _ => "users.bulk.deactivated_many",
    };
    Ok(Redirect::back().with("status", message(key, &[("count", done.to_string())])))
}
