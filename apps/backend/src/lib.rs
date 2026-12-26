//! `bootstrap` assemble l'application ; tout le métier vit dans `modules`.

pub mod bootstrap;
pub mod modules;

// `#[laravel::test]` appelle `app::testing::create`.
pub use bootstrap::{configure, create, testing};
