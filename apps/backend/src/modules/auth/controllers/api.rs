//! Connexion API par jeton Bearer (client mobile).

use laravel::hash;
use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::modules::auth::access::{login_refusal, record_failed_login, record_login};
use crate::modules::auth::authz::grants_for;
use crate::modules::auth::contracts::{self, Me};
use crate::modules::auth::guards::current_token_id;
use crate::modules::auth::transformers::user_transformer;
use crate::modules::auth::validators::ApiLogin;
use crate::modules::auth::{ApiToken, User};
use crate::modules::core::audit::Origin;

/// `POST /api/auth/login` : vérifie les identifiants sans session et émet un jeton.
pub async fn login(form: ValidRequest<ApiLogin>) -> laravel::Result<Json<contracts::IssuedToken>> {
    let (form, request) = form.into_parts();
    let email = form.email.to_lowercase();
    let user = User::first_where(User::email.eq(&email)).await?;

    // Même coût bcrypt que l'email existe ou non : pas d'énumération des comptes par le temps.
    let matches = match &user {
        Some(User {
            password: Some(password),
            ..
        }) => hash::check(form.password.as_str(), password).await,
        _ => {
            let _ = hash::make(form.password.as_str()).await;
            false
        }
    };

    let Some(mut user) = user.filter(|_| matches) else {
        record_failed_login(&email, "password", &Origin::from_request(&request, None)).await?;
        invalid!(email => "auth.login.failed");
    };
    if let Some(refusal) = login_refusal(&user) {
        record_failed_login(&email, user.status.code(), &Origin::from_request(&request, None)).await?;
        laravel::abort!(403, refusal);
    }
    let origin = Origin::from_request(&request, Some(user.id));
    record_login(&mut user, &origin, &form.device_name).await?;

    let plain = ApiToken::generate_plain();
    create!(ApiToken {
        user: &user,
        name: &form.device_name,
        token_hash: ApiToken::hash(&plain),
    })
    .await?;

    Ok(Json(contracts::IssuedToken {
        token: plain,
        user: user_transformer::to_shared(&user),
    }))
}

/// `GET /api/me`
pub async fn me(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Me>> {
    let grants = grants_for(&user).await?;

    Ok(Json(Me {
        user: user_transformer::to_shared(&user),
        is_super: grants.is_super,
        capabilities: grants.capabilities.clone(),
    }))
}

/// `POST /api/auth/logout` : révoque seulement le jeton de cette requête.
pub async fn logout(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<NoContent> {
    if let Some(token_id) = current_token_id() {
        ApiToken::query().filter(ApiToken::id.eq(token_id)).delete().await?;
        Origin::from_request(&request, Some(user.id))
            .entry("auth.token_revoked")
            .target("user", user.id)
            .record()
            .await?;
    }

    Ok(NoContent)
}
