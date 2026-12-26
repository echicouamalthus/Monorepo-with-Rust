use laravel::prelude::*;

use crate::modules::auth::controllers::{forgot_password, passwords, two_factor_challenge, web};
use crate::modules::core::routing;

/// Zone site, réservée aux invités : la connexion (S01), le code 2FA (S02), le mot de passe
/// oublié (S03) et le lien de réinitialisation (S04).
pub fn routes(route: &mut Router) {
    routing::invites(route, |route| {
        route.get("/login", web::show_login);
        route.post("/login", web::login);
        route.get("/two-factor-challenge", two_factor_challenge::show);
        route.post("/two-factor-challenge", two_factor_challenge::store);
        route.get("/forgot-password", forgot_password::show);
        route.post("/forgot-password", forgot_password::store);
        route.get("/reset-password/{token}", passwords::show_reset);
        route.post("/reset-password", passwords::reset);
    });
}
