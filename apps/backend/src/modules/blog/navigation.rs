use crate::modules::core::navigation::{NavItem, NavTab};

/// L'entrée « Blog » de la barre latérale (D-096) : la lecture pour tous les connectés,
/// la rédaction et le classement pour ceux qui en ont le droit.
pub const NAV: NavItem = NavItem {
    module: "blog",
    label: "blog.nav.module",
    denied: "blog.nav.denied",
    icon: "newspaper",
    added_on: "2026-12-08",
    tabs: &[
        NavTab {
            label: "blog.nav.articles",
            route: "/blog",
            requires: &[],
            one_of: &[],
            soon: false,
        },
        NavTab {
            label: "blog.nav.writing",
            route: "/admin/blog/posts",
            requires: &["admin.access"],
            one_of: &["blog.write", "blog.publish"],
            soon: false,
        },
        NavTab {
            label: "blog.nav.categories",
            route: "/admin/blog/categories",
            requires: &["admin.access", "blog.taxonomy"],
            one_of: &[],
            soon: false,
        },
        NavTab {
            label: "blog.nav.tags",
            route: "/admin/blog/tags",
            requires: &["admin.access", "blog.taxonomy"],
            one_of: &[],
            soon: false,
        },
        NavTab {
            label: "blog.nav.authors",
            route: "/admin/blog/authors",
            requires: &["admin.access", "blog.taxonomy"],
            one_of: &[],
            soon: false,
        },
    ],
};
