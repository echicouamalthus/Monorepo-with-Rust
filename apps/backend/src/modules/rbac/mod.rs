//! Module `rbac` : l'administration des rôles (S40 à S42, M40 à M43, D-063). Liste, éditeur
//! des droits et de leurs portées, comparaison, création, duplication. L'attribution d'un rôle
//! à un compte reste sur la fiche utilisateur (`users`). Les demandes d'accès (E05, M06, S43,
//! M45, D-120) y sont aussi : les accorder revient à attribuer un rôle. Importe `core`, `auth` et
//! `users`.

pub mod actions;
pub mod contracts;
pub mod controllers;
pub mod database;
pub mod enums;
pub mod models;
pub mod navigation;
pub mod policies;
mod provider;
pub mod queries;
mod routes;
pub mod search;
pub mod validators;

pub use enums::RbacCapability;
pub use provider::RbacServiceProvider;
