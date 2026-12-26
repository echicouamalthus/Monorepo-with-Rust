use laravel::prelude::*;

use crate::modules::core::controllers::{home, preferences};
use crate::modules::core::routing::{self, APP_HOME};

/// Zone app : `/app` (S09) et le choix du thème. Zone admin : `/admin` (S10).
pub fn routes(route: &mut Router) {
    route.get(APP_HOME, home::app);
    route.put("/preferences/theme", preferences::update_theme);

    routing::admin(route, |route| {
        route.get("/", home::admin);
    });
}
