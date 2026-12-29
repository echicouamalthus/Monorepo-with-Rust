//! Module `auth` : identité (`User`), connexion web (session) et API (jetons), rôles en base.
//! N'importe que `core`.

pub mod access;
pub mod authz;
pub mod contracts;
pub mod controllers;
pub mod database;
pub mod enums;
pub mod guards;
pub mod mail;
pub mod models;
mod provider;
mod routes;
pub mod routing;
pub mod transformers;
pub mod two_factor;
pub mod validators;

pub use guards::ApiTokens;
pub use models::{
    ApiToken, RecoveryCode, Role, RoleAssignment, RoleCapability, SessionRecord, TwoFactorSecret, User, UserFactory,
    UserStatus,
};
pub use provider::AuthServiceProvider;
