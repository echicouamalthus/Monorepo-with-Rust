use laravel::prelude::*;

use crate::modules::auth::controllers::{account_password, passwords, two_factor, web};

/// Zone app : la déconnexion, S07 (mot de passe temporaire à remplacer, D-114), la 2FA de son
/// compte (S06, M61, M62) et M63.
pub fn routes(route: &mut Router) {
    route.post("/logout", web::logout);
    route.get("/password/change", passwords::edit);
    route.put("/password/change", passwords::update);
    route.get("/two-factor/setup", two_factor::setup);
    route.post("/two-factor", two_factor::store);
    route.delete("/two-factor", two_factor::destroy);
    route.post("/two-factor/confirmation", two_factor::confirm);
    route.post("/two-factor/recovery-codes", two_factor::regenerate);
    route.put("/account/password", account_password::update);
}
