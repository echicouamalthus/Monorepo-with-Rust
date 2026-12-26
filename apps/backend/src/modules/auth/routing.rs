//! Le groupe `protege` des fichiers `routes/api.rs` (D-095). Il vit dans `auth` car il
//! dépend du guard `ApiTokens` ; tout module peut l'importer.

use laravel::auth::Authenticate;
use laravel::prelude::*;

use super::ApiTokens;

/// Dans `api.rs` : routes protégées par le jeton Bearer (guard `ApiTokens`).
pub fn protege(route: &mut Router, routes: impl FnOnce(&mut Router)) {
    route.middleware(Authenticate::via::<ApiTokens>()).group(routes);
}
