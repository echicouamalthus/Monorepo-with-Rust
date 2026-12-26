use crate::modules::core::search::{SearchKind, SearchShortcut};

/// « Journal d'audit · suspensions » : S50 filtré sur la famille des comptes.
pub const SHORTCUTS: [SearchShortcut; 1] = [SearchShortcut {
    kind: SearchKind::Page,
    label: "audit.search.suspensions",
    hint: "audit.search.hint",
    icon: "scroll-text",
    route: "/admin/audit?action=accounts",
    requires: &["admin.access", "audit.view"],
    soon: false,
}];
