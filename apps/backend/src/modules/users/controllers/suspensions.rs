//! M21 : suspendre un compte.

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::suspend_user;
use crate::modules::users::validators::SuspendUser;

/// `POST /admin/users/{user}/suspension`
pub async fn store(
    Authenticated(me): Authenticated<User>,
    mut user: User,
    form: ValidRequest<SuspendUser>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let closed = suspend_user::handle(&me, &mut user, input, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with(
        "status",
        message(
            "users.suspend.done",
            &[("name", user.name.as_str()), ("count", &closed.to_string())],
        ),
    ))
}
