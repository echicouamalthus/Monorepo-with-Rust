use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::modules::core::routing;
use crate::modules::teams::controllers::{team_candidates, team_icons, team_members, teams};

/// Zone admin : `/admin/teams…`. M30 et M31 sont des fenêtres de S30 et S31 : ni page de
/// création ni page d'édition.
pub fn routes(route: &mut Router) {
    routing::admin(route, |route| {
        route.get("/teams/candidates", team_candidates::index);
        route.get("/teams/icons", team_icons::index);
        resource!(teams).except([Action::Create, Action::Edit]);
        route.post("/teams/{team}/members", team_members::store);
        route.delete("/teams/{team}/members/{user}", team_members::destroy);
    });
}
