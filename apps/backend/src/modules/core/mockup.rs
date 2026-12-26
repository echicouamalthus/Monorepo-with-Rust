//! Valeurs de la maquette pour l'accueil S09 (D-116), à retirer quand les modules métier
//! (stock, tâches, ventes) et les widgets d'accueil (T7-06) existeront.

/// « Mes raccourcis » : icône, clés du nom et de la phrase.
pub const SHORTCUTS: [(&str, &str, &str); 3] = [
    ("package", "core.home.shortcuts.stock", "core.home.shortcuts.stock_hint"),
    (
        "list-checks",
        "core.home.shortcuts.tasks",
        "core.home.shortcuts.tasks_hint",
    ),
    (
        "shopping-cart",
        "core.home.shortcuts.sales",
        "core.home.shortcuts.sales_hint",
    ),
];

/// « Mes tâches du jour » : titre, clé de l'échéance, couleur.
pub const TASKS: [(&str, &str, &str); 4] = [
    (
        "Inventaire zone 4 · rayon câbles",
        "core.home.due.today_at?time=16:00",
        "danger",
    ),
    ("Valider la réception ART-0203", "core.home.due.today", "warning"),
    ("Relancer le fournisseur Legrand CI", "core.home.due.tomorrow", "muted"),
    ("Mettre à jour les seuils d'alerte", "core.home.due.friday", "muted"),
];

/// La cloche de la topbar (Pages/Interactions · Notifications) : icône, clés du titre et du
/// détail, non lue. À remplacer par les vraies notifications (T6).
pub const NOTIFICATIONS: [(&str, &str, &str, bool); 5] = [
    (
        "shield-check",
        "core.notifications.demo.role_changed",
        "core.notifications.demo.role_changed_detail",
        true,
    ),
    (
        "log-in",
        "core.notifications.demo.failed_logins",
        "core.notifications.demo.failed_logins_detail",
        true,
    ),
    (
        "key-round",
        "core.notifications.demo.api_key",
        "core.notifications.demo.api_key_detail",
        true,
    ),
    (
        "user-plus",
        "core.notifications.demo.joined_team",
        "core.notifications.demo.joined_team_detail",
        false,
    ),
    (
        "shield-check",
        "core.notifications.demo.without_mfa",
        "core.notifications.demo.without_mfa_detail",
        false,
    ),
];
