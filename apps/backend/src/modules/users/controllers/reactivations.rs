//! « Réactiver » du bandeau E21 : action directe, sans fenêtre (03 §3.3).

use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::reactivate_user;
use crate::modules::users::policies::UserPolicy;

/// `POST /admin/users/{user}/reactivation`
pub async fn store(
    Authenticated(me): Authenticated<User>,
    mut user: User,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(UserPolicy::suspend, &user).await?;
    reactivate_user::handle(&me, &mut user, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with("status", message("users.reactivation.done", &[("name", &user.name)])))
}
