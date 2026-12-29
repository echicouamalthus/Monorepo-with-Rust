//! Module `blog` : articles (brouillon → publié), auteurs, catégories, tags, images.
//! Importe `core` et `auth`.
//!
//! Choix A : un rédacteur (`blog.write`) modifie ses brouillons ; un article publié,
//! seul un éditeur (`blog.publish`) le modifie ou le dépublie.

pub mod actions;
mod audit;
pub mod content;
pub mod contracts;
pub mod controllers;
pub mod database;
pub mod enums;
pub mod events;
pub mod listeners;
pub mod models;
pub mod navigation;
pub mod policies;
mod provider;
pub mod queries;
mod routes;
pub mod transformers;
pub mod validators;

pub use enums::BlogCapability;
pub use provider::BlogServiceProvider;
