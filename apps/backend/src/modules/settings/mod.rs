//! Module `settings` : pour l'instant les listes de référence (05 §3.6, D-086), construites
//! au minimum pour la fiche utilisateur (D-109). Paramètres et champs personnalisés viendront
//! avec leurs écrans. Importe `core` et `auth`.

pub mod database;
pub mod navigation;
mod provider;
mod references;
mod routes;

pub use provider::SettingsServiceProvider;
pub use references::{ReferenceList, ReferenceValue};
