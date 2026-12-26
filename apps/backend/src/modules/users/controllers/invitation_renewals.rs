//! S27 « Renvoyer » : un nouveau lien, valable 7 jours ; l'ancien cesse de fonctionner.

use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::resend_invitation;
use crate::modules::users::models::Invitation;
use crate::modules::users::policies::UserPolicy;

/// `POST /admin/users/invitations/{invitation}/renewal`
pub async fn store(
    Authenticated(me): Authenticated<User>,
    mut invitation: Invitation,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(UserPolicy::invite, ()).await?;
    resend_invitation::handle(&me, &mut invitation, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with(
        "status",
        message("users.invitation.resent", &[("email", invitation.email.as_str())]),
    ))
}
