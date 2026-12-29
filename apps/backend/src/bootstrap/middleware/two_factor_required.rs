//! D-117 : un compte dont un rôle (ou l'organisation, RG-17) exige la 2FA ne va pas plus loin que S06 tant qu'il ne l'a pas
//! activée. Ici, et non dans `auth`, car l'admin qui navigue au nom d'un compte (U5, module
//! `users`) n'a pas à activer la 2FA de ce compte à sa place.

use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::modules::auth::{User, two_factor};
use crate::modules::users::IMPERSONATOR_SESSION_KEY;

/// S06 lui-même, la déconnexion, les préférences d'affichage et S07 (le mot de passe
/// temporaire passe d'abord).
const ALLOWED_WITHOUT_TWO_FACTOR: [&str; 4] = ["/two-factor", "/logout", "/preferences/", "/password/change"];

#[middleware]
pub async fn require_two_factor(request: Request, next: Next) -> laravel::Result<Response> {
    let path = request.uri().path().to_owned();
    let impersonating = request
        .session()
        .ok()
        .is_some_and(|session| session.has(IMPERSONATOR_SESSION_KEY));
    if !impersonating
        && !ALLOWED_WITHOUT_TWO_FACTOR
            .iter()
            .any(|allowed| path.starts_with(allowed))
        && let Some(user) = request.user::<User>().await?
        && two_factor::required(&user).await?
        && !two_factor::is_enabled(&user).await?
    {
        return Ok(Redirect::to("/two-factor/setup").into_response());
    }
    Ok(next.run(request).await)
}
