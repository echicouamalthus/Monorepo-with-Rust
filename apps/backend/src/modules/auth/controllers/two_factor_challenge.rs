//! S02 : le code de l'application, ou un code de secours, après le mot de passe.

use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::auth::access::{login_refusal, record_failed_login};
use crate::modules::auth::contracts::TwoFactorChallengeProps;
use crate::modules::auth::controllers::web::{PENDING_LOGIN_SECONDS, PendingLogin, open_session};
use crate::modules::auth::two_factor::{self, PENDING_LOGIN_KEY, TRUSTED_COOKIE, TRUSTED_DAYS};
use crate::modules::auth::validators::TwoFactorChallenge;
use crate::modules::core::audit::Origin;
use crate::modules::core::contracts;

/// La connexion en attente, si elle n'a pas expiré.
fn pending(session: &Session) -> Option<PendingLogin> {
    session
        .get::<PendingLogin>(PENDING_LOGIN_KEY)
        .filter(|pending| laravel::now().timestamp().as_second() - pending.at <= PENDING_LOGIN_SECONDS)
}

/// `GET /two-factor-challenge` : sans mot de passe validé juste avant, retour à la connexion.
pub async fn show(session: Session) -> laravel::Result<Response> {
    if pending(&session).is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    Ok(contracts::render(TwoFactorChallengeProps {}).into_response())
}

/// `POST /two-factor-challenge` : 5 échecs par minute au plus, par compte et par IP (D-059).
/// Un code de secours ne sert qu'une fois (CA-06).
pub async fn store(
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<TwoFactorChallenge>,
) -> laravel::Result<Response> {
    let (input, request) = form.into_parts();
    let Some(pending) = pending(&session) else {
        session.forget(PENDING_LOGIN_KEY);
        return Ok(Redirect::to("/login")
            .with("status", "auth.two_factor.expired")
            .into_response());
    };
    let Some(mut user) = User::find(pending.user_id).await? else {
        session.forget(PENDING_LOGIN_KEY);
        return Ok(Redirect::to("/login").into_response());
    };

    let limit = Limit::per_minute(5);
    let key = format!("two-factor:{}|{}", user.id, request.ip());
    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(code => "auth.login.locked");
    }
    if !two_factor::verify(&user, &input.code, input.recovery).await? {
        rate_limit::hit(&key, limit).await?;
        record_failed_login(&user.email, "two_factor", &Origin::from_request(&request, None)).await?;
        if input.recovery {
            invalid!(code => "auth.two_factor.invalid_recovery");
        }
        invalid!(code => "auth.two_factor.invalid_code");
    }
    rate_limit::clear(&key).await?;
    session.forget(PENDING_LOGIN_KEY);

    if let Some(refusal) = login_refusal(&user) {
        return Ok(Redirect::to("/login").with("status", refusal).into_response());
    }
    if input.recovery {
        let left = two_factor::remaining_recovery_codes(&user).await?;
        Origin::from_request(&request, Some(user.id))
            .entry("auth.recovery_code_used")
            .target("user", user.id)
            .after(json!({ "remaining": left }))
            .record()
            .await?;
    }

    let redirect = open_session(&auth, &request, &mut user, pending.remember).await?;
    if input.trust
        && let Some(secret) = two_factor::secret_of(&user).await?
    {
        let cookie =
            Cookie::new(TRUSTED_COOKIE, two_factor::trusted_value(user.id, &secret)).max_age(TRUSTED_DAYS.days());
        return Ok(redirect.with_cookie(cookie).into_response());
    }
    Ok(redirect.into_response())
}
