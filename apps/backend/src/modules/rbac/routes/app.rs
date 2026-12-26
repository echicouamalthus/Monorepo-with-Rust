use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::modules::core::routing;
use crate::modules::rbac::controllers::{
    access_request_decisions, access_requests, role_comparisons, role_duplicates, roles,
};

/// Zone admin : `/admin/roles…` et les demandes d'accès S43 (M45 accorde ou refuse). M40
/// (« Nouveau rôle ») est une fenêtre de S40 : pas de page de création ; la comparaison S42
/// choisit ses deux rôles dans l'écran. Hors zone admin : la demande M06, ouverte à tout compte
/// connecté depuis l'écran 403.
pub fn routes(route: &mut Router) {
    route.post("/access-requests", access_requests::store);
    routing::admin(route, |route| {
        route.get("/roles/compare", role_comparisons::index);
        resource!(roles).except([Action::Create, Action::Show]);
        route.post("/roles/{role}/duplicates", role_duplicates::store);
        route.get("/roles/access-requests", access_requests::index);
        route.post(
            "/roles/access-requests/{access_request}/grants",
            access_request_decisions::grant,
        );
        route.post(
            "/roles/access-requests/{access_request}/refusals",
            access_request_decisions::refuse,
        );
    });
}
