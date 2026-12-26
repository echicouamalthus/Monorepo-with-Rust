//! Recherche Ctrl K (Pages/Interactions · Recherche Ctrl K) : chaque module déclare ses
//! raccourcis dans son `search.rs` (actions et pages filtrées) ; `core` garde ceux que
//! l'utilisateur a le droit d'ouvrir et y ajoute les onglets de sa barre latérale. Le front
//! filtre ces entrées en local et ne les écrit jamais en dur (D-105).

use serde::Serialize;
use specta::Type;

use crate::modules::core::navigation::Navigation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SearchKind {
    /// « Actions » : ouvre l'écran où l'action se fait.
    Action,
    /// « Pages » : un écran, éventuellement avec un filtre posé.
    Page,
}

/// Un raccourci déclaré par un module.
#[derive(Debug, Clone, Copy)]
pub struct SearchShortcut {
    pub kind: SearchKind,
    /// Clé i18n du libellé (« Suspendre un utilisateur… »).
    pub label: &'static str,
    /// Clé i18n de la mention de droite (« Action », « Utilisateurs »).
    pub hint: &'static str,
    pub icon: &'static str,
    pub route: &'static str,
    /// Tous ces droits sont nécessaires.
    pub requires: &'static [&'static str],
    /// Maquetté mais sans écran encore (D-116) : le choix annonce « Bientôt ».
    pub soon: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct SearchEntry {
    pub kind: SearchKind,
    pub label: String,
    pub hint: String,
    pub icon: String,
    pub route: String,
    pub soon: bool,
}

/// Ce que la palette reçoit : les entrées et, si l'utilisateur peut voir les comptes, l'adresse
/// qui cherche les personnes (groupe « Utilisateurs »).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
pub struct SearchCatalog {
    pub entries: Vec<SearchEntry>,
    pub people: Option<String>,
}

/// Les raccourcis autorisés, puis chaque onglet de la navigation (déjà filtrée par droits).
pub fn build(navigation: &Navigation, shortcuts: &[SearchShortcut], allows: impl Fn(&str) -> bool) -> Vec<SearchEntry> {
    let declared = shortcuts
        .iter()
        .filter(|shortcut| shortcut.requires.iter().all(|capability| allows(capability)))
        .map(|shortcut| SearchEntry {
            kind: shortcut.kind,
            label: shortcut.label.to_owned(),
            hint: shortcut.hint.to_owned(),
            icon: shortcut.icon.to_owned(),
            route: shortcut.route.to_owned(),
            soon: shortcut.soon,
        });
    let pages = navigation.bar.iter().chain(&navigation.others).flat_map(|entry| {
        entry.tabs.iter().map(|tab| SearchEntry {
            kind: SearchKind::Page,
            label: tab.label.clone(),
            hint: entry.label.clone(),
            icon: entry.icon.clone(),
            route: tab.route.clone(),
            soon: tab.soon,
        })
    });
    declared.chain(pages).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::core::navigation::{NavEntry, NavLink};

    const SHORTCUTS: [SearchShortcut; 2] = [
        SearchShortcut {
            kind: SearchKind::Action,
            label: "users.search.invite",
            hint: "core.search.action",
            icon: "user-plus",
            route: "/admin/users?invite=1",
            requires: &["users.invite"],
            soon: false,
        },
        SearchShortcut {
            kind: SearchKind::Page,
            label: "users.search.filter_suspended",
            hint: "users.nav.module",
            icon: "list",
            route: "/admin/users?status=suspended",
            requires: &["users.view"],
            soon: false,
        },
    ];

    #[test]
    fn keeps_allowed_shortcuts_then_the_navigation_tabs() {
        let navigation = Navigation {
            home: "/admin".into(),
            bar: vec![NavEntry {
                module: "users".into(),
                label: "users.nav.module".into(),
                icon: "users".into(),
                route: "/admin/users".into(),
                added_on: "2026-01-01".into(),
                soon: false,
                tabs: vec![NavLink {
                    label: "users.nav.users".into(),
                    route: "/admin/users".into(),
                    soon: false,
                }],
            }],
            others: vec![],
        };
        let entries = build(&navigation, &SHORTCUTS, |capability| capability == "users.view");
        let labels: Vec<&str> = entries.iter().map(|entry| entry.label.as_str()).collect();
        assert_eq!(labels, ["users.search.filter_suspended", "users.nav.users"]);
        assert_eq!(entries[1].hint, "users.nav.module");
    }
}
