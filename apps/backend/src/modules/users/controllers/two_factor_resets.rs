//! M64 : réinitialiser la double authentification d'un compte (téléphone perdu, D-121).

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::reset_two_factor;
use crate::modules::users::validators::ResetUserTwoFactor;

/// `POST /admin/users/{user}/two-factor-reset`
pub async fn store(
    Authenticated(me): Authenticated<User>,
    mut user: User,
    form: ValidRequest<ResetUserTwoFactor>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let closed =
        reset_two_factor::handle(&mut user, input.sign_out, &Origin::from_request(&request, Some(me.id))).await?;

    let key = if closed > 0 {
        "users.two_factor_reset.done_signed_out"
    } else {
        "users.two_factor_reset.done"
    };
    Ok(Redirect::back().with(
        "status",
        message(
            key,
            &[("name", user.first_name.as_str()), ("count", &closed.to_string())],
        ),
    ))
}
