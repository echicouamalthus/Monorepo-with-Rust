use crate::modules::core::navigation::{NavItem, NavTab};

/// « Rôles » (bouclier) : une entrée de la barre à part entière dans la maquette (D-096).
pub const NAV: NavItem = NavItem {
    module: "roles",
    label: "rbac.nav.roles",
    denied: "rbac.nav.denied",
    icon: "shield-check",
    added_on: "2026-12-07",
    // S43 (/admin/roles/access-requests, D-120) reste sous Rôles sans onglet : la maquette de
    // S40 n'en montre pas ; on y arrive par Ctrl K, puis par la cloche (T7-02).
    tabs: &[NavTab {
        label: "rbac.nav.roles",
        route: "/admin/roles",
        requires: &["admin.access", "rbac.view"],
        one_of: &[],
        soon: false,
    }],
};
