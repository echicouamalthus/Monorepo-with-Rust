use laravel::prelude::*;

use crate::modules::core::routing;
use crate::modules::users::controllers::invitation_acceptance;

/// Zone site : l'acceptation d'une invitation (S05, E23), réservée aux invités.
pub fn routes(route: &mut Router) {
    routing::invites(route, |route| {
        route.get("/invitations/{token}", invitation_acceptance::show);
        route.post("/invitations/{token}", invitation_acceptance::store);
    });
}
