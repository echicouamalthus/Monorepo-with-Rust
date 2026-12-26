use crate::modules::core::navigation::{NavItem, NavTab};

/// « Paramètres » : maquetté (page 06), écran à venir (D-116).
pub const NAV: NavItem = NavItem {
    module: "settings",
    label: "settings.nav.module",
    denied: "settings.nav.denied",
    icon: "settings",
    added_on: "2026-12-07",
    tabs: &[NavTab {
        label: "settings.nav.module",
        route: "/admin/settings",
        requires: &["admin.access"],
        one_of: &[],
        soon: true,
    }],
};
