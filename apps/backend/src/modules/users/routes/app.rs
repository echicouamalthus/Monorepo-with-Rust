use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::modules::core::routing;
use crate::modules::users::controllers::{
    account, bulk_deactivations, bulk_roles, bulk_suspensions, bulk_teams, impersonation, import_previews,
    invitation_renewals, invitations, password_resets, reactivations, sign_outs, suspensions, two_factor_resets,
    user_activity, user_avatars, user_imports, user_lookups, user_roles, user_sessions, user_teams, users,
};

/// Zone admin : `/admin/users…` (les rôles sont dans `rbac`). Zone app : la fin de l'impersonation,
/// car l'utilisateur impersonné n'a pas forcément accès à `/admin`, et Mon profil (S60). Aucun compte ne se
/// supprime (D-052) : la fiche (S21) remplace l'ancien formulaire d'édition.
pub fn routes(route: &mut Router) {
    routing::admin(route, |route| {
        // S25 est une fenêtre de S20 : `store` invite ou crée les comptes (D-113).
        route.get("/users/invitations", invitations::index);
        route.delete("/users/invitations/{invitation}", invitations::destroy);
        route.post("/users/invitations/{invitation}/renewal", invitation_renewals::store);
        // S26 (import CSV) et M29 (actions groupées sur la sélection de S20).
        route.post("/users/imports/preview", import_previews::store);
        route.post("/users/imports", user_imports::store);
        route.post("/users/bulk/roles", bulk_roles::store);
        route.post("/users/bulk/suspensions", bulk_suspensions::store);
        route.post("/users/bulk/deactivations", bulk_deactivations::store);
        route.post("/users/bulk/teams", bulk_teams::store);
        route.get("/users/lookup", user_lookups::index);
        resource!(users).except([Action::Create, Action::Edit, Action::Destroy]);
        route.get("/users/{user}/roles", user_roles::index);
        route.post("/users/{user}/roles", user_roles::store);
        route.delete("/users/{user}/roles/{role}", user_roles::destroy);
        route.post("/users/{user}/avatar", user_avatars::store);
        route.delete("/users/{user}/avatar", user_avatars::destroy);
        route.get("/users/{user}/teams", user_teams::index);
        route.post("/users/{user}/teams", user_teams::store);
        route.get("/users/{user}/sessions", user_sessions::index);
        route.delete("/users/{user}/sessions/{session_record}", user_sessions::destroy);
        route.post("/users/{user}/sign-outs", sign_outs::store);
        route.get("/users/{user}/activity", user_activity::index);
        route.post("/users/{user}/suspension", suspensions::store);
        route.post("/users/{user}/reactivation", reactivations::store);
        route.post("/users/{user}/password-reset", password_resets::store);
        route.post("/users/{user}/two-factor-reset", two_factor_resets::store);
        route.post("/users/{user}/impersonate", impersonation::store);
    });

    route.delete("/impersonation", impersonation::destroy);

    // S60 « Mon profil » (D-087) : sa propre fiche, sans droit particulier.
    route.get("/account", account::show);
    route.put("/account", account::update);
    route.get("/account/roles", account::roles);
    route.get("/account/teams", account::teams);
    route.get("/account/sessions", account::sessions);
    route.delete("/account/sessions/{session_record}", account::destroy_session);
    route.post("/account/sign-outs", account::sign_out_others);
    route.get("/account/activity", account::activity);
    route.post("/account/avatar", account::store_avatar);
    route.delete("/account/avatar", account::destroy_avatar);
}
