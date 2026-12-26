//! Menu de la barre latérale (D-096, D-100) : chaque module déclare son entrée dans son
//! `navigation.rs` ; `core` filtre, trie et découpe, puis le serveur envoie le résultat dans
//! la prop partagée `navigation`. Le front n'écrit aucune entrée en dur (D-105).

use serde::Serialize;
use specta::Type;

/// Places de modules dans la barre, Accueil non compris (D-096).
pub const BAR_SIZE: usize = 5;

/// L'entrée d'un module, déclarée dans `modules/<m>/navigation.rs`.
#[derive(Debug, Clone, Copy)]
pub struct NavItem {
    /// Clé du module (`users`), celle de `navigation.order` (D-100).
    pub module: &'static str,
    /// Libellé (clé i18n à partir de T1-03).
    pub label: &'static str,
    /// Titre de l'écran 403 quand un onglet du module est refusé (« Vous n'avez pas accès aux rôles »).
    pub denied: &'static str,
    /// Nom d'une icône Lucide (`users`, `newspaper`).
    pub icon: &'static str,
    /// Date d'ajout du module (`AAAA-MM-JJ`) : sans ordre réglé, les plus récents d'abord.
    pub added_on: &'static str,
    /// Les sous-pages, affichées en onglets dans l'en-tête des pages du module.
    /// L'entrée mène au premier onglet autorisé ; sans onglet autorisé, elle disparaît.
    pub tabs: &'static [NavTab],
}

/// Un onglet : visible si l'utilisateur a **tous** les droits de `requires` et, quand
/// `one_of` n'est pas vide, **au moins un** des siens (les mêmes règles que la policy).
#[derive(Debug, Clone, Copy)]
pub struct NavTab {
    pub label: &'static str,
    pub route: &'static str,
    pub requires: &'static [&'static str],
    pub one_of: &'static [&'static str],
    /// Maquetté mais sans écran encore (D-116) : affiché, le clic annonce « Bientôt ».
    pub soon: bool,
}

impl NavTab {
    fn visible(&self, allows: &impl Fn(&str) -> bool) -> bool {
        self.requires.iter().all(|capability| allows(capability))
            && (self.one_of.is_empty() || self.one_of.iter().any(|capability| allows(capability)))
    }
}

/// Ce que reçoit le front : `bar` (5 au plus) et `others` (menu ⋯, M07).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
pub struct Navigation {
    /// L'espace de l'utilisateur (Accueil) : `/admin` ou `/app`.
    pub home: String,
    pub bar: Vec<NavEntry>,
    pub others: Vec<NavEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct NavEntry {
    pub module: String,
    pub label: String,
    pub icon: String,
    /// La route du premier onglet autorisé.
    pub route: String,
    pub added_on: String,
    /// Le premier onglet autorisé n'a pas encore d'écran (D-116).
    pub soon: bool,
    /// Les onglets autorisés, dans l'ordre déclaré.
    pub tabs: Vec<NavLink>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct NavLink {
    pub label: String,
    pub route: String,
    pub soon: bool,
}

/// 1. retire les modules désactivés (RG-20) et ce que l'utilisateur n'a pas le droit de voir
///    (FR-106) ; 2. trie selon `order` (D-100), puis du plus récent au plus ancien ;
///    3. découpe : [`BAR_SIZE`] dans la barre, le reste dans « Autres modules ».
pub fn build(
    home: &str,
    items: &[NavItem],
    allows: impl Fn(&str) -> bool,
    enabled: impl Fn(&str) -> bool,
    order: Option<&[String]>,
) -> Navigation {
    let mut entries: Vec<NavEntry> = items
        .iter()
        .filter(|item| enabled(item.module))
        .filter_map(|item| {
            let tabs: Vec<NavLink> = item
                .tabs
                .iter()
                .filter(|tab| tab.visible(&allows))
                .map(|tab| NavLink {
                    label: tab.label.to_owned(),
                    route: tab.route.to_owned(),
                    soon: tab.soon,
                })
                .collect();
            let first = tabs.first()?;
            let (route, soon) = (first.route.clone(), first.soon);

            Some(NavEntry {
                module: item.module.to_owned(),
                label: item.label.to_owned(),
                icon: item.icon.to_owned(),
                route,
                added_on: item.added_on.to_owned(),
                soon,
                tabs,
            })
        })
        .collect();

    // Rang dans `order` (absent : après tous les classés), puis le plus récent d'abord.
    let rank = |module: &str| {
        order
            .and_then(|order| order.iter().position(|key| key == module))
            .unwrap_or(usize::MAX)
    };
    entries.sort_by(|a, b| {
        rank(&a.module)
            .cmp(&rank(&b.module))
            .then_with(|| b.added_on.cmp(&a.added_on))
            .then_with(|| a.module.cmp(&b.module))
    });

    let others = if entries.len() > BAR_SIZE {
        entries.split_off(BAR_SIZE)
    } else {
        Vec::new()
    };

    Navigation {
        home: home.to_owned(),
        bar: entries,
        others,
    }
}

/// L'écran visé par `path` (l'onglet au plus long préfixe) quand l'utilisateur ne peut pas
/// l'ouvrir : son module et le premier droit qui manque (E05).
pub fn denied<'a>(
    path: &str,
    items: &'a [NavItem],
    allows: impl Fn(&str) -> bool,
) -> Option<(&'a NavItem, &'a NavTab, &'a str)> {
    let path = path.split('?').next().unwrap_or(path);
    let (item, tab) = items
        .iter()
        .flat_map(|item| item.tabs.iter().map(move |tab| (item, tab)))
        .filter(|(_, tab)| {
            let route = tab.route.split('?').next().unwrap_or(tab.route);
            path == route || path.strip_prefix(route).is_some_and(|rest| rest.starts_with('/'))
        })
        .max_by_key(|(_, tab)| tab.route.len())?;
    if tab.visible(&allows) {
        return None;
    }
    let missing = tab
        .requires
        .iter()
        .find(|capability| !allows(capability))
        .or_else(|| tab.one_of.first())?;
    Some((item, tab, missing))
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPEN: &[NavTab] = &[NavTab {
        label: "Liste",
        route: "/liste",
        requires: &[],
        one_of: &[],
        soon: false,
    }];

    fn item(module: &'static str, added_on: &'static str) -> NavItem {
        NavItem {
            module,
            label: module,
            denied: module,
            icon: "square",
            added_on,
            tabs: OPEN,
        }
    }

    fn modules(entries: &[NavEntry]) -> Vec<&str> {
        entries.iter().map(|entry| entry.module.as_str()).collect()
    }

    #[test]
    fn the_five_most_recent_modules_fill_the_bar_and_the_rest_go_under_more() {
        let items = [
            item("a", "2026-12-01"),
            item("b", "2026-12-02"),
            item("c", "2026-12-03"),
            item("d", "2026-12-04"),
            item("e", "2026-12-05"),
            item("f", "2026-12-06"),
            item("g", "2026-12-07"),
        ];

        let navigation = build("/admin", &items, |_| true, |_| true, None);

        assert_eq!(modules(&navigation.bar), ["g", "f", "e", "d", "c"]);
        assert_eq!(modules(&navigation.others), ["b", "a"]);
    }

    #[test]
    fn no_more_menu_without_overflow() {
        let items = [item("a", "2026-12-01"), item("b", "2026-12-02")];

        let navigation = build("/app", &items, |_| true, |_| true, None);

        assert_eq!(modules(&navigation.bar), ["b", "a"]);
        assert!(navigation.others.is_empty());
        assert_eq!(navigation.home, "/app");
    }

    #[test]
    fn the_organisation_order_comes_first_then_the_most_recent() {
        let items = [
            item("a", "2026-12-01"),
            item("b", "2026-12-02"),
            item("c", "2026-12-03"),
        ];
        let order = vec!["a".to_owned(), "inconnu".to_owned()];

        let navigation = build("/admin", &items, |_| true, |_| true, Some(&order));

        assert_eq!(modules(&navigation.bar), ["a", "c", "b"]);
    }

    #[test]
    fn disabled_modules_and_tabs_without_rights_disappear() {
        const TABS: &[NavTab] = &[
            NavTab {
                label: "Liste",
                route: "/admin/x",
                requires: &["admin.access", "x.view"],
                one_of: &[],
                soon: false,
            },
            NavTab {
                label: "Lecture",
                route: "/x",
                requires: &[],
                one_of: &[],
                soon: false,
            },
        ];
        let x = NavItem {
            module: "x",
            label: "X",
            denied: "X",
            icon: "square",
            added_on: "2026-12-01",
            tabs: TABS,
        };
        let items = [x, item("off", "2026-12-02")];

        let member = build("/app", &items, |_| false, |module| module != "off", None);
        assert_eq!(modules(&member.bar), ["x"]);
        assert_eq!(member.bar[0].route, "/x");
        assert_eq!(member.bar[0].tabs.len(), 1);

        let admin = build("/admin", &items, |_| true, |module| module != "off", None);
        assert_eq!(admin.bar[0].route, "/admin/x");
        assert_eq!(admin.bar[0].tabs.len(), 2);
    }

    #[test]
    fn a_refused_screen_names_its_module_and_the_first_missing_right() {
        const TABS: &[NavTab] = &[
            NavTab {
                label: "Liste",
                route: "/admin/x",
                requires: &["admin.access", "x.view"],
                one_of: &[],
                soon: false,
            },
            NavTab {
                label: "Réglages",
                route: "/admin/x/settings",
                requires: &["x.manage"],
                one_of: &[],
                soon: false,
            },
        ];
        let items = [NavItem {
            module: "x",
            label: "X",
            denied: "x.nav.denied",
            icon: "square",
            added_on: "2026-12-01",
            tabs: TABS,
        }];
        let admin_only = |capability: &str| capability == "admin.access";

        let (item, _, missing) = denied("/admin/x/12/edit?tab=a", &items, admin_only).expect("refusé");
        assert_eq!((item.denied, missing), ("x.nav.denied", "x.view"));
        assert_eq!(
            denied("/admin/x/settings", &items, admin_only).map(|(_, _, m)| m),
            Some("x.manage")
        );
        assert!(denied("/admin/xyz", &items, admin_only).is_none());
        assert!(denied("/admin/x", &items, |_| true).is_none());
    }

    #[test]
    fn a_module_without_any_allowed_tab_is_hidden() {
        const TABS: &[NavTab] = &[NavTab {
            label: "Liste",
            route: "/admin/x",
            requires: &["x.view"],
            one_of: &[],
            soon: false,
        }];
        let items = [NavItem {
            module: "x",
            label: "X",
            denied: "X",
            icon: "square",
            added_on: "2026-12-01",
            tabs: TABS,
        }];

        assert!(build("/app", &items, |_| false, |_| true, None).bar.is_empty());
    }
}
