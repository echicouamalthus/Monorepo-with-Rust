//! Branchement des routes des modules (D-095) et zones de l'interface (D-097).
//!
//! Chaque module a trois fichiers, `routes/{site,app,api}.rs`, que son provider passe à
//! [`modules`]. À l'intérieur, des groupes nommés précisent le cas : [`invites`] (site.rs),
//! [`admin`] (app.rs) et `auth::routing::protege` (api.rs, il dépend du guard de `auth`).

use laravel::auth::Authenticate;
use laravel::container::{Inject, Registrar};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use super::authz::{self, Authorizer, Capability, CoreCapability};

/// Préfixe d'URL de la zone **admin**.
pub const ADMIN_PREFIX: &str = "/admin";

/// Accueil de la zone **app** (S09).
pub const APP_HOME: &str = "/app";

/// Branche les trois fichiers de routes d'un module :
/// - `site` : zone **site**, visible sans connexion ;
/// - `app` : zones **app** et **admin**, session obligatoire ;
/// - `api` : routes `/api/...`, sans jeton sauf dans un groupe `protege`.
pub fn modules(registrar: &mut Registrar, site: fn(&mut Router), app: fn(&mut Router), api: fn(&mut Router)) {
    registrar.routing().web(move |route| {
        site(route);
        route.middleware(Authenticate).group(app);
    });
    registrar.routing().api(api);
}

/// Dans `site.rs` : pages réservées aux invités (connexion…). Un utilisateur connecté est
/// renvoyé vers son espace (`/admin` ou `/app`).
pub fn invites(route: &mut Router, routes: impl FnOnce(&mut Router)) {
    route.middleware(send_to_space).group(routes);
}

/// Dans `app.rs` : zone **admin**, préfixe `/admin` et droit `admin.access`.
pub fn admin(route: &mut Router, routes: impl FnOnce(&mut Router)) {
    route
        .prefix(ADMIN_PREFIX)
        .middleware(authz::require(CoreCapability::AdminAccess.name()))
        .group(routes);
}

/// L'espace de l'utilisateur de cette requête : `/admin` s'il a `admin.access`, sinon `/app` ;
/// `None` pour un invité (D-097).
pub async fn space(authorizer: &dyn Authorizer, request: &Request) -> laravel::Result<Option<&'static str>> {
    if !authorizer.authenticated(request).await? {
        return Ok(None);
    }
    let admin = authorizer.allows(request, CoreCapability::AdminAccess.name()).await?;

    Ok(Some(if admin { ADMIN_PREFIX } else { APP_HOME }))
}

/// Middleware du groupe [`invites`].
#[middleware]
async fn send_to_space(authorizer: Inject<dyn Authorizer>, request: Request, next: Next) -> laravel::Result<Response> {
    match space(&*authorizer, &request).await? {
        Some(url) => Ok(Redirect::to(url).into_response()),
        None => Ok(next.run(request).await),
    }
}

/// Une valeur prête pour une chaîne de requête (`?search=Ressources%20humaines`).
pub fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
