//! M26 : déconnecter toutes les sessions d'un compte.

use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::sign_out_user;
use crate::modules::users::policies::UserPolicy;

/// `POST /admin/users/{user}/sign-outs`
pub async fn store(
    Authenticated(me): Authenticated<User>,
    mut user: User,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(UserPolicy::update, &user).await?;
    let closed = sign_out_user::all(&mut user, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with(
        "status",
        message("users.sessions.all_closed", &[("count", closed.to_string())]),
    ))
}
