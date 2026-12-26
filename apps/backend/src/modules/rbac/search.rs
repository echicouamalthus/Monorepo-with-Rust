use crate::modules::core::search::{SearchKind, SearchShortcut};

/// « Demandes d'accès » (S43, D-120) : sans onglet sous Rôles, on y arrive par Ctrl K en
/// attendant la cloche (T7-02).
pub const SHORTCUTS: [SearchShortcut; 1] = [SearchShortcut {
    kind: SearchKind::Page,
    label: "rbac.search.access_requests",
    hint: "rbac.nav.roles",
    icon: "send",
    route: "/admin/roles/access-requests",
    requires: &["admin.access", "rbac.manage"],
    soon: false,
}];
