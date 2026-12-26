//! S21 · Photo de profil : la fenêtre de l'avatar envoie l'image ou la retire.

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::update_avatar;
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::validators::UpdateAvatar;

/// `POST /admin/users/{user}/avatar`
pub async fn store(
    Authenticated(me): Authenticated<User>,
    mut user: User,
    form: ValidRequest<UpdateAvatar>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    update_avatar::store(&mut user, input.photo, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with(
        "status",
        message("users.avatar.saved", &[("name", user.first_name.as_str())]),
    ))
}

/// `DELETE /admin/users/{user}/avatar`
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    mut user: User,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(UserPolicy::update, &user).await?;
    update_avatar::remove(&mut user, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with(
        "status",
        message("users.avatar.removed", &[("name", user.first_name.as_str())]),
    ))
}
