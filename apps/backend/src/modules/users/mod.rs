//! Module `users` : administration des utilisateurs, attribution des rôles, impersonation web,
//! fiche utilisateur (D-109). Les rôles eux-mêmes sont dans `rbac` (D-063). Importe `core`, `auth` et `settings`.

pub mod actions;
pub mod contracts;
pub mod controllers;
pub mod database;
pub mod enums;
mod guards;
mod imports;
mod invitations;
pub mod mail;
pub mod mockup;
pub mod models;
pub mod navigation;
pub mod policies;
mod provider;
pub mod queries;
mod routes;
pub mod search;
pub mod transformers;
pub mod validators;

pub use enums::UsersCapability;
pub use provider::UsersServiceProvider;

/// Clé de session : l'id de l'admin qui agit au nom d'un autre utilisateur.
pub const IMPERSONATOR_SESSION_KEY: &str = "impersonator_id";
/// Clé de session : l'heure de début de l'impersonation (bandeau M90, « depuis 10:14 »).
pub const IMPERSONATION_STARTED_KEY: &str = "impersonation_started_at";
/// Clé de session : la page d'où l'impersonation est partie, où « Revenir à mon compte » ramène.
pub const IMPERSONATION_RETURN_KEY: &str = "impersonation_return";
