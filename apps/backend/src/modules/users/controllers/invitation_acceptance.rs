//! S05 : l'invité ouvre son lien, confirme son nom, choisit son mot de passe et arrive connecté.
//! E23 : lien expiré, révoqué, déjà utilisé ou inconnu.

use laravel::auth::Auth;
use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::modules::auth::access::record_login;
use crate::modules::auth::authz::user_can;
use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::{Capability, CoreCapability};
use crate::modules::core::contracts;
use crate::modules::core::routing::{ADMIN_PREFIX, APP_HOME};
use crate::modules::users::actions::accept_invitation;
use crate::modules::users::contracts::{AcceptInvitationProps, InvalidInvitationProps};
use crate::modules::users::models::{Invitation, InvitationStatus};
use crate::modules::users::validators::AcceptInvitation;

/// La raison de E23, en clé.
fn refusal(invitation: Option<&Invitation>) -> &'static str {
    match invitation.map(|invitation| invitation.status) {
        None => "users.invitation.invalid_unknown",
        Some(InvitationStatus::Accepted) => "users.invitation.invalid_accepted",
        Some(InvitationStatus::Revoked) => "users.invitation.invalid_revoked",
        Some(InvitationStatus::Pending | InvitationStatus::Expired) => "users.invitation.invalid_expired",
    }
}

/// `GET /invitations/{token}`
pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    let invitation = Invitation::find_by_token(&token).await?;
    let user = match &invitation {
        Some(invitation) if invitation.is_open() => User::find(invitation.user_id).await?,
        _ => None,
    };
    let (Some(invitation), Some(user)) = (invitation.as_ref().filter(|_| user.is_some()), user) else {
        return Ok(contracts::render(InvalidInvitationProps {
            reason: refusal(invitation.as_ref()).to_owned(),
            email: invitation.map(|invitation| invitation.email),
        }));
    };
    let inviter = match invitation.invited_by {
        Some(id) => User::find(id).await?.map(|inviter| inviter.name),
        None => None,
    };
    let roles: Vec<Role> = user.roles().get().await?;

    Ok(contracts::render(AcceptInvitationProps {
        token,
        email: user.email.clone(),
        first_name: user.first_name.clone(),
        last_name: user.last_name.clone(),
        inviter,
        roles: roles.into_iter().map(|role| role.label).collect(),
        expires_at: invitation.expires_at,
    }))
}

/// `POST /invitations/{token}` : compte actif, connecté, puis son espace (D-097).
pub async fn store(
    auth: Auth<User>,
    Params(token): Params<String>,
    form: ValidRequest<AcceptInvitation>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let Some(mut invitation) = Invitation::find_by_token(&token).await? else {
        invalid!(password => "users.invitation.closed");
    };
    let origin = Origin::from_request(&request, Some(invitation.user_id));
    let mut user = accept_invitation::handle(&mut invitation, input, &origin).await?;
    auth.login(&user).await?;
    record_login(&mut user, &origin, "web").await?;

    Ok(Redirect::to(
        if user_can(&user, CoreCapability::AdminAccess.name()).await? {
            ADMIN_PREFIX
        } else {
            APP_HOME
        },
    ))
}
