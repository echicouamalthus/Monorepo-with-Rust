//! Module `teams` : les équipes, leurs membres, leur responsable et leur rôle par défaut (S30,
//! S31, M30 à M34, E30). Les membres héritent du rôle par défaut (RG-07), calculé et jamais
//! stocké. Importe `core` et `auth`.

pub mod actions;
pub mod contracts;
pub mod controllers;
pub mod database;
mod directory;
pub mod enums;
pub mod icons;
pub mod models;
pub mod policies;
mod provider;
pub mod queries;
mod routes;
pub mod svg;
pub mod validators;

pub use enums::TeamsCapability;
pub use provider::TeamsServiceProvider;
