use crate::modules::core::navigation::{NavItem, NavTab};

/// L'entrée « Utilisateurs » de la barre latérale (D-096) : onglets de la maquette S20.
pub const NAV: NavItem = NavItem {
    module: "users",
    label: "users.nav.module",
    denied: "users.nav.denied",
    icon: "users",
    added_on: "2026-12-07",
    tabs: &[
        NavTab {
            label: "users.nav.users",
            route: "/admin/users",
            requires: &["admin.access", "users.view"],
            one_of: &[],
            soon: false,
        },
        // S30 (module `teams`), onglet du module Utilisateurs dans la maquette.
        NavTab {
            label: "users.nav.teams",
            route: "/admin/teams",
            requires: &["admin.access", "teams.view"],
            one_of: &[],
            soon: false,
        },
        NavTab {
            label: "users.nav.invitations",
            route: "/admin/users/invitations",
            requires: &["admin.access", "users.invite"],
            one_of: &[],
            soon: false,
        },
    ],
};
