//! Modules de l'application : un domaine = un dossier, et dans chaque module
//! un dossier par rôle (voir `ARCHITECTURE.md` à la racine du monorepo) :
//!
//! ```text
//! <module>/
//!   mod.rs          ce que le module expose aux autres
//!   provider.rs     branche ses routes et ses migrations
//!   routes/         site.rs (sans connexion), app.rs (connecté, dont /admin), api.rs (D-095)
//!   controllers/  validators/  policies/  actions/  queries/  transformers/
//!   models/  events/  listeners/  enums/
//!   database/{migrations,factories,seeders}/
//!   ui/{pages,components,layouts}/   le front Vue du module
//! ```
//!
//! Dépendances autorisées entre modules : voir `tests/bootstrap/architecture.rs`.

pub mod audit;
pub mod auth;
pub mod blog;
pub mod core;
pub mod rbac;
pub mod settings;
pub mod teams;
pub mod users;

use laravel::foundation::Providers;

use self::audit::AuditCapability;
use self::blog::BlogCapability;
use self::core::authz::{Capability, CapabilitySpec, CoreCapability};
use self::core::navigation::NavItem;
use self::core::search::SearchShortcut;
use self::rbac::RbacCapability;
use self::teams::TeamsCapability;
use self::users::UsersCapability;

/// Appelé par `app.rs` (`with_providers`). Les providers s'exécutent dans cet ordre.
pub fn register(providers: &mut Providers) {
    providers
        .add(core::CoreServiceProvider)
        .add(auth::AuthServiceProvider)
        .add(settings::SettingsServiceProvider)
        .add(audit::AuditServiceProvider)
        .add(users::UsersServiceProvider)
        .add(teams::TeamsServiceProvider)
        .add(rbac::RbacServiceProvider)
        .add(blog::BlogServiceProvider);
}

/// Les entrées de menu déclarées par les modules (`navigation.rs`, D-096).
pub fn navigation() -> Vec<NavItem> {
    vec![
        users::navigation::NAV,
        rbac::navigation::NAV,
        audit::navigation::NAV,
        settings::navigation::NAV,
        blog::navigation::NAV,
    ]
}

/// Les raccourcis de la recherche Ctrl K déclarés par les modules (`search.rs`).
pub fn search_shortcuts() -> Vec<SearchShortcut> {
    users::search::SHORTCUTS
        .into_iter()
        .chain(rbac::search::SHORTCUTS)
        .chain(audit::search::SHORTCUTS)
        .collect()
}

/// L'ordre de la barre dans la maquette, tant que l'organisation ne règle pas le sien (D-100).
pub const DEFAULT_ORDER: [&str; 4] = ["users", "roles", "audit", "settings"];

/// Toutes les capabilities déclarées par les modules : ce qu'un super-admin reçoit,
/// et la liste proposée par l'écran des rôles.
pub fn capabilities() -> Vec<&'static str> {
    capability_specs().into_iter().map(|spec| spec.name).collect()
}

/// Les mêmes, avec leur place dans la grille des permissions effectives (S28, D-111).
/// L'ordre est celui des groupes et des ressources affichés.
pub fn capability_specs() -> Vec<CapabilitySpec> {
    fn specs<C: Capability>() -> impl Iterator<Item = CapabilitySpec> {
        C::all().iter().map(|capability| capability.spec())
    }
    specs::<CoreCapability>()
        .chain(specs::<UsersCapability>())
        .chain(specs::<TeamsCapability>())
        .chain(specs::<RbacCapability>())
        .chain(specs::<AuditCapability>())
        .chain(specs::<BlogCapability>())
        .collect()
}

/// La liste fermée des codes d'audit (05 §5.1) : l'union des `enums::AUDIT_CODES` des modules.
pub fn audit_codes() -> Vec<&'static str> {
    [
        auth::enums::AUDIT_CODES,
        users::enums::AUDIT_CODES,
        teams::enums::AUDIT_CODES,
        rbac::enums::AUDIT_CODES,
        audit::enums::AUDIT_CODES,
        blog::enums::AUDIT_CODES,
    ]
    .concat()
}
