//! Connexion web par session, pour les pages Inertia.

use laravel::auth::Auth;
use laravel::inertia::{Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use serde::{Deserialize, Serialize};

use crate::modules::auth::User;
use crate::modules::auth::access::{login_refusal, record_failed_login, record_login};
use crate::modules::auth::authz::user_can;
use crate::modules::auth::contracts::LoginProps;
use crate::modules::auth::two_factor::{self, PENDING_LOGIN_KEY, TRUSTED_COOKIE};
use crate::modules::auth::validators::WebLogin;
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::{Capability, CoreCapability};
use crate::modules::core::contracts;
use crate::modules::core::controllers::home;

/// `GET /login` → `src/modules/auth/ui/pages/login.vue`. `Authenticate` y envoie les invités.
#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    contracts::render(LoginProps {})
}

/// `POST /login` : 5 échecs par minute au plus, par email et par IP (D-059). Avec la 2FA,
/// le code est demandé ensuite (S02) ; sinon, la page demandée avant la connexion, `/admin`
/// avec `admin.access` ou `/app` (D-097).
pub async fn login(auth: Auth<User>, session: Session, login: ValidRequest<WebLogin>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(email => "auth.login.locked");
    }

    // `validate` plutôt que `attempt`, dont le message d'échec est en anglais.
    // Les adresses sont enregistrées en minuscules (RG-02).
    let email = login.email.to_lowercase();
    let Some(mut user) = auth.validate(&email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        record_failed_login(&email, "password", &Origin::from_request(login.request(), None)).await?;
        invalid!(email => "auth.login.failed");
    };
    if let Some(refusal) = login_refusal(&user) {
        let origin = Origin::from_request(login.request(), None);
        record_failed_login(&email, user.status.code(), &origin).await?;
        invalid!(email => refusal);
    }
    rate_limit::clear(&key).await?;

    complete_login(&auth, &session, login.request(), &mut user, login.remember).await
}

/// La connexion en attente du code (S02) : le mot de passe est bon, le second facteur manque.
#[derive(Debug, Serialize, Deserialize)]
pub struct PendingLogin {
    pub user_id: u64,
    pub remember: bool,
    /// Secondes Unix : au-delà de `PENDING_LOGIN_SECONDS`, il faut recommencer.
    pub at: i64,
}

/// Le temps laissé pour saisir le code après le mot de passe.
pub const PENDING_LOGIN_SECONDS: i64 = 600;

/// Ouvre la session, sauf si la 2FA est active et que cet appareil n'a pas la confiance du
/// compte : la connexion attend alors le code (S02).
pub async fn complete_login(
    auth: &Auth<User>,
    session: &Session,
    request: &Request,
    user: &mut User,
    remember: bool,
) -> laravel::Result<Redirect> {
    if let Some(secret) = two_factor::secret_of(user).await?
        && secret.confirmed_at.is_some()
        && !two_factor::is_trusted(request.cookie(TRUSTED_COOKIE).as_deref(), user.id, &secret)
    {
        session.put(
            PENDING_LOGIN_KEY,
            PendingLogin {
                user_id: user.id,
                remember,
                at: laravel::now().timestamp().as_second(),
            },
        );
        return Ok(Redirect::to("/two-factor-challenge"));
    }
    open_session(auth, request, user, remember).await
}

/// La session s'ouvre et la connexion est inscrite au journal, puis l'espace du compte.
pub async fn open_session(
    auth: &Auth<User>,
    request: &Request,
    user: &mut User,
    remember: bool,
) -> laravel::Result<Redirect> {
    let origin = Origin::from_request(request, Some(user.id));
    auth.login(user).remember(remember).await?;
    record_login(user, &origin, "web").await?;

    if user_can(user, CoreCapability::AdminAccess.name()).await? {
        Ok(Redirect::intended(home::admin, ()))
    } else {
        Ok(Redirect::intended(home::app, ()))
    }
}

/// `POST /logout`
pub async fn logout(auth: Auth<User>, inertia: Inertia, request: Request) -> laravel::Result<Redirect> {
    if let Some(id) = auth.id().await? {
        Origin::from_request(&request, Some(id))
            .entry("auth.logout")
            .target("user", id)
            .record()
            .await?;
    }
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/login"))
}
