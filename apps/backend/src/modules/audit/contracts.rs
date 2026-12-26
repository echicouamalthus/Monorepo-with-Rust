//! Ce que le module envoie au front : le journal S50, son détail S51 et l'export M50.

use laravel::time::Timestamp;
use serde::Serialize;
use specta::Type;
use specta_typescript::Number;

use crate::modules::core::contracts::{Contracts, PageOf, PageProps};

/// Un choix de filtre ; `label` est une clé, ou un nom de personne (lu par `tr`).
#[derive(Debug, Clone, Serialize, Type)]
pub struct AuditOption {
    pub value: String,
    pub label: String,
}

/// Qui a agi : une personne, le système (tâche planifiée) ou personne de connu (échec de
/// connexion sur une adresse inconnue). `name` est un nom ou une clé.
#[derive(Debug, Clone, Serialize, Type)]
pub struct AuditActor {
    pub kind: String,
    pub name: String,
    pub avatar_url: Option<String>,
}

/// Une ligne de S50 : « Awa Mensah · a modifié le rôle · Comptable ».
#[derive(Debug, Serialize, Type)]
pub struct AuditRow {
    #[specta(type = Number)]
    pub id: u64,
    #[specta(type = String)]
    pub occurred_at: Timestamp,
    pub actor: AuditActor,
    pub icon: String,
    /// La phrase qui suit l'acteur (clé).
    pub phrase: String,
    /// Le nom de la cible (rôle, personne), en gras après la phrase.
    pub target: Option<String>,
    /// `neutral`, `warning` ou `danger` : la couleur de la cible.
    pub tone: String,
    pub ip_address: Option<String>,
    /// L'adresse du détail, filtres compris.
    pub url: String,
}

/// Une valeur modifiée dans S51. `field` : les morceaux du libellé (clés ou textes) joints par
/// « · » ; `before` et `after` : des clés ou des valeurs, les secrets masqués.
#[derive(Debug, Serialize, Type)]
pub struct AuditChange {
    pub field: Vec<String>,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// Le panneau de détail S51.
#[derive(Debug, Serialize, Type)]
pub struct AuditDetail {
    #[specta(type = Number)]
    pub id: u64,
    /// « A-20261218-0412 ».
    pub reference: String,
    pub title: String,
    pub icon: String,
    pub actor: AuditActor,
    #[specta(type = String)]
    pub occurred_at: Timestamp,
    pub ip_address: Option<String>,
    /// « Chrome · macOS », ou une clé quand l'appareil est inconnu.
    pub device: Option<String>,
    /// « Rôle « Comptable » » : une clé avec ses valeurs.
    pub resource: Option<String>,
    pub changes: Vec<AuditChange>,
    /// « Ouvrir le rôle Comptable » : le libellé (clé) et l'adresse de la cible.
    pub open_label: Option<String>,
    pub open_url: Option<String>,
    /// L'adresse qui ferme le panneau, filtres compris.
    pub close_url: String,
}

/// Les filtres en cours ; une valeur vide = tout.
#[derive(Debug, Clone, Serialize, Type)]
pub struct AuditFilterState {
    pub search: Option<String>,
    pub actor: String,
    pub action: String,
    pub period: String,
}

/// Un nombre d'événements par période, pour « 1 284 événements seront exportés » (M50).
#[derive(Debug, Serialize, Type)]
pub struct AuditPeriodCount {
    pub period: String,
    #[specta(type = Number)]
    pub count: u64,
}

/// Un format d'export ; `soon` : visible mais pas encore disponible (PDF, D-119).
#[derive(Debug, Serialize, Type)]
pub struct AuditFormat {
    pub value: String,
    pub label: String,
    pub description: String,
    pub soon: bool,
}

/// `audit/index` (S50, S51) : la page du journal, et l'entrée ouverte s'il y en a une.
#[derive(Debug, Serialize, Type)]
pub struct AuditIndexProps {
    pub entries: PageOf<AuditRow>,
    pub selected: Option<AuditDetail>,
    pub filters: AuditFilterState,
    pub actors: Vec<AuditOption>,
    pub actions: Vec<AuditOption>,
    pub periods: Vec<AuditOption>,
    /// Durée de conservation affichée dans le sous-titre (« conservés 12 mois »).
    #[specta(type = Number)]
    pub retention_months: u64,
    pub can_export: bool,
    /// Les nombres d'événements de chaque période, avec les autres filtres en cours (M50).
    pub export_counts: Vec<AuditPeriodCount>,
    pub formats: Vec<AuditFormat>,
}

impl PageProps for AuditIndexProps {
    const COMPONENT: &'static str = "audit/index";
}

pub fn register(contracts: &mut Contracts) {
    contracts
        .page::<AuditIndexProps>()
        .add::<crate::modules::audit::validators::AuditFilters>();
}
