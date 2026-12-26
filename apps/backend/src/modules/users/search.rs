use crate::modules::core::search::{SearchKind, SearchShortcut};

/// Cherche les comptes par nom ou e-mail pour le groupe « Utilisateurs » de la palette.
pub const PEOPLE_ROUTE: &str = "/admin/users/lookup";
pub const PEOPLE_REQUIRES: [&str; 2] = ["admin.access", "users.view"];

const fn filter(label: &'static str, route: &'static str) -> SearchShortcut {
    SearchShortcut {
        kind: SearchKind::Page,
        label,
        hint: "users.nav.module",
        icon: "list",
        route,
        requires: &["admin.access", "users.view"],
        soon: false,
    }
}

/// Les raccourcis Ctrl K du module (maquette : « Suspendre un utilisateur… », « Inviter des
/// utilisateurs », « Utilisateurs · filtre Suspendu »).
pub const SHORTCUTS: [SearchShortcut; 6] = [
    // Suspendre se fait depuis une ligne ou une fiche : la liste des comptes actifs.
    SearchShortcut {
        kind: SearchKind::Action,
        label: "users.search.suspend",
        hint: "core.search.action",
        icon: "ban",
        route: "/admin/users?status=active",
        requires: &["admin.access", "users.view", "users.suspend"],
        soon: false,
    },
    SearchShortcut {
        kind: SearchKind::Action,
        label: "users.search.invite",
        hint: "core.search.action",
        icon: "user-plus",
        route: "/admin/users?invite=1",
        requires: &["admin.access", "users.invite"],
        soon: false,
    },
    filter("users.search.filter_active", "/admin/users?status=active"),
    filter("users.search.filter_invited", "/admin/users?status=invited"),
    filter("users.search.filter_suspended", "/admin/users?status=suspended"),
    filter("users.search.filter_deactivated", "/admin/users?status=deactivated"),
];
