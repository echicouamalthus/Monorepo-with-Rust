//! Module `core` : le socle partagé par tous les modules.
//! Il n'importe **aucun** autre module (vérifié par `tests/bootstrap/architecture.rs`).

pub mod audit;
pub mod authz;
pub mod contracts;
pub mod controllers;
pub mod devices;
pub mod errors;
pub mod i18n;
pub mod mockup;
pub mod navigation;
mod provider;
mod routes;
pub mod routing;
pub mod search;
pub mod settings;
pub mod validators;

pub use provider::CoreServiceProvider;
