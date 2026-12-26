//! Module `audit` : le journal (`audit_logs`) et l'implémentation du contrat
//! `core::audit::AuditLog` (D-062), et ses écrans : le journal S50, son détail S51 et l'export
//! M50 (T5-04). Importe `core` et `auth`.

pub mod contracts;
mod controllers;
pub mod enums;
pub mod events;
mod log;
pub mod navigation;
mod provider;
pub mod queries;
mod routes;
pub mod search;
pub mod validators;

pub use enums::AuditCapability;
pub use log::{AuditLogEntry, DatabaseAuditLog};
pub use provider::AuditServiceProvider;
