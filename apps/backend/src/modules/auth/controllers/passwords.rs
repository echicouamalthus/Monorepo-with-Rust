//! S07 : remplacer un mot de passe temporaire (D-114). S04 : choisir un nouveau mot de passe
//! depuis un lien, envoyé par un administrateur (M23) ou demandé sur S03.

use laravel::auth::{Auth, Passwords};
use laravel::inertia::Page;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::modules::auth::User;
use crate::modules::auth::access::login_refusal;
use crate::modules::auth::authz::user_can;
use crate::modules::auth::contracts::{PasswordChangeProps, ResetPasswordProps};
use crate::modules::auth::controllers::web::complete_login;
use crate::modules::auth::validators::{ChangeTemporaryPassword, ResetLink, ResetPassword};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::{Capability, CoreCapability};
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;
use crate::modules::core::routing::{ADMIN_PREFIX, APP_HOME};

/// `/admin` avec `admin.access`, sinon `/app` (D-097).
pub async fn space_of(user: &User) -> laravel::Result<&'static str> {
    Ok(if user_can(user, CoreCapability::AdminAccess.name()).await? {
        ADMIN_PREFIX
    } else {
        APP_HOME
    })
}

/// `GET /password/change` (S07). Sans mot de passe temporaire, la page n'a pas lieu d'être.
pub async fn edit(Authenticated(me): Authenticated<User>) -> laravel::Result<Response> {
    if !me.must_change_password {
        return Ok(Redirect::to(space_of(&me).await?).into_response());
    }
    Ok(contracts::render(PasswordChangeProps {
        first_name: me.first_name.clone(),
        last_name: me.last_name.clone(),
        email: me.email.clone(),
    })
    .into_response())
}

/// `PUT /password/change` : le temporaire cesse de fonctionner, cet appareil reste connecté.
pub async fn update(
    auth: Auth<User>,
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<ChangeTemporaryPassword>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    if !me.must_change_password {
        return Ok(Redirect::to(space_of(&me).await?));
    }
    auth.update_password(&input.password).await?;
    let mut me = User::find_or_fail(me.id).await?;
    update!(me {
        name: User::full_name(&input.first_name, &input.last_name),
        first_name: input.first_name.trim(),
        last_name: input.last_name.trim(),
        must_change_password: false,
    })
    .await?;
    Origin::from_request(&request, Some(me.id))
        .entry("user.password_changed")
        .target("user", me.id)
        .record()
        .await?;

    Ok(Redirect::to(space_of(&me).await?).with("status", message("auth.password.changed", &[] as &[(&str, &str)])))
}

/// `GET /reset-password/{token}?email=…` (S04). Un lien expiré, utilisé ou remplacé affiche
/// son explication au lieu du formulaire.
#[laravel::auth::page(reset_password)]
pub async fn show_reset(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    let valid = passwords.validate(&email, &token).await?.is_some();

    Ok(contracts::render(ResetPasswordProps { token, email, valid }))
}

/// `POST /reset-password` : un lien sert une fois ; toutes les autres sessions du compte se
/// ferment, puis le compte arrive connecté dans son espace (maquette « Enregistrer et me connecter »),
/// après son code s'il a la 2FA.
pub async fn reset(
    passwords: Passwords<User>,
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<ResetPassword>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    if passwords.validate(&input.email, &input.token).await?.is_none() {
        invalid!(email => "auth.reset.invalid");
    }
    let mut user = passwords.reset(&input.email, &input.token, &input.password).await?;
    if user.must_change_password {
        update!(user {
            must_change_password: false
        })
        .await?;
    }
    let origin = Origin::from_request(&request, Some(user.id));
    origin
        .entry("user.password_reset")
        .target("user", user.id)
        .record()
        .await?;
    if let Some(refusal) = login_refusal(&user) {
        // Un compte suspendu garde son nouveau mot de passe, mais n'entre pas.
        return Ok(Redirect::to("/login").with("status", refusal));
    }
    // Avec la 2FA, le code reste demandé : le lien seul n'ouvre pas la session (S02).
    Ok(complete_login(&auth, &session, &request, &mut user, false)
        .await?
        .with("status", "auth.reset.done"))
}
