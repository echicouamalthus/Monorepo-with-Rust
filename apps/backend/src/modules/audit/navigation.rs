use crate::modules::core::navigation::{NavItem, NavTab};

/// « Journal d'audit » (S50).
pub const NAV: NavItem = NavItem {
    module: "audit",
    label: "audit.nav.module",
    denied: "audit.nav.denied",
    icon: "scroll-text",
    added_on: "2026-12-07",
    tabs: &[NavTab {
        label: "audit.nav.module",
        route: "/admin/audit",
        requires: &["admin.access", "audit.view"],
        one_of: &[],
        soon: false,
    }],
};
