//! Module `settings` : les listes de référence (05 §3.6, D-086) et les paramètres de
//! l'organisation (D-078), lus par les autres modules via `core::settings`. Leurs écrans et les
//! champs personnalisés viendront ensuite. Importe `core` et `auth`.

pub mod database;
pub mod enums;
pub mod navigation;
mod provider;
mod reader;
mod references;
mod routes;

pub use provider::SettingsServiceProvider;
pub use reader::Setting;
pub use references::{ReferenceList, ReferenceValue};
