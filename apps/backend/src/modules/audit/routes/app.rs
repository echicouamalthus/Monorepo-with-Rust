use laravel::prelude::*;

use crate::modules::audit::controllers::{exports, journal};
use crate::modules::core::routing;

/// Zone admin : le journal S50, son détail S51 (panneau de la même page) et l'export M50.
pub fn routes(route: &mut Router) {
    routing::admin(route, |route| {
        route.get("/audit", journal::index);
        route.get("/audit/export", exports::show);
        route.get("/audit/{audit_log_entry}", journal::show);
    });
}
