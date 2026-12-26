//! Les trois fichiers de routes du module, ni plus ni moins (D-095) :
//! `site.rs` (sans connexion), `app.rs` (connexion obligatoire, dont `/admin`), `api.rs` (`/api/v1`).
//! Le provider les branche avec `core::routing::modules`.

mod api;
mod app;
mod site;

pub use self::api::routes as api;
pub use self::app::routes as app;
pub use self::site::routes as site;
