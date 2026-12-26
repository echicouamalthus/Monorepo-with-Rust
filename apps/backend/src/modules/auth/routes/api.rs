use laravel::prelude::*;

use crate::modules::auth::controllers::api;
use crate::modules::auth::routing;

/// `/api/auth/login` sans jeton ; `protege` : jeton exigé.
pub fn routes(route: &mut Router) {
    route.post("/auth/login", api::login);

    routing::protege(route, |route| {
        route.get("/me", api::me);
        route.post("/auth/logout", api::logout);
    });
}
