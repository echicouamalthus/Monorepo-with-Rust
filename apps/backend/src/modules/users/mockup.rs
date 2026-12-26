//! Valeurs de la maquette S20 sans donnée derrière (D-116) : équipes (U4) et double
//! authentification (phase 2FA). Réunies ici pour disparaître d'un bloc quand elles existeront.

/// Les équipes de la maquette (« 08 · Équipes ») et leur nombre de membres.
pub const TEAM_LIST: [(&str, u64); 7] = [
    ("Direction", 4),
    ("Finance", 9),
    ("Technique", 12),
    ("Ventes", 11),
    ("Support", 6),
    ("Ressources humaines", 3),
    ("Logistique", 3),
];

/// « 7 équipes » de l'en-tête et de l'onglet.
pub const TEAMS: u64 = TEAM_LIST.len() as u64;

/// L'indicatif de la maquette S25.
pub const PHONE_PREFIX: &str = "+225";

/// La colonne « Équipe » des comptes de la maquette ; les autres affichent « — ».
pub fn team_of(email: &str) -> Option<&'static str> {
    match email {
        "awa.mensah@mzgroupe.ci" | "jean.koffi@mzgroupe.ci" => Some("Direction"),
        "kofi.diallo@mzgroupe.ci" | "fatou.ndiaye@mzgroupe.ci" => Some("Finance"),
        "ibrahim.sow@mzgroupe.ci" => Some("Technique"),
        "yao.kouassi@mzgroupe.ci" => Some("Ventes"),
        "mariam.traore@mzgroupe.ci" => Some("Support"),
        _ => None,
    }
}

/// « Mot de passe · Changé il y a 42 jours » : aucune date de changement n'est encore gardée.
pub const PASSWORD_AGE_DAYS: i64 = 42;

/// L'appartenance d'un compte à son équipe (S21 · Équipes).
pub struct Membership {
    pub team: &'static str,
    pub lead: bool,
    /// « responsable depuis juin 2025 » : date ISO, mise en forme par le front.
    pub since: Option<&'static str>,
    /// Le rôle par défaut de l'équipe, hérité par ses membres.
    pub inherited_role: Option<&'static str>,
}

pub fn membership_of(email: &str) -> Option<Membership> {
    let team = team_of(email)?;
    Some(match email {
        "kofi.diallo@mzgroupe.ci" => Membership {
            team,
            lead: true,
            since: Some("2025-06-12"),
            inherited_role: Some("Comptable"),
        },
        "awa.mensah@mzgroupe.ci" => Membership {
            team,
            lead: true,
            since: None,
            inherited_role: None,
        },
        _ => Membership {
            team,
            lead: false,
            since: None,
            inherited_role: None,
        },
    })
}

/// Le rôle par défaut de chaque équipe, hérité par ses membres (« Ajouter à une équipe »).
pub fn team_default_role(team: &str) -> Option<&'static str> {
    match team {
        "Finance" => Some("accountant"),
        "Technique" => Some("developer"),
        "Ventes" => Some("sales"),
        "Support" => Some("support"),
        "Ressources humaines" => Some("hr"),
        "Logistique" => Some("warehouse"),
        _ => None,
    }
}

/// Le nombre de membres d'une équipe de la maquette.
pub fn team_size(team: &str) -> u64 {
    TEAM_LIST
        .iter()
        .find(|(name, _)| *name == team)
        .map_or(0, |(_, size)| *size)
}

/// La ville des adresses IP de la démo (aucune géolocalisation n'est faite).
pub fn city_of(ip: Option<&str>) -> Option<&'static str> {
    match ip? {
        "41.202.8.77" | "102.67.13.4" => Some("Abidjan"),
        "105.112.44.9" => Some("Lagos"),
        _ => None,
    }
}

/// « Contact d'urgence » des champs personnalisés (Paramètres › Champs personnalisés, à venir).
pub fn emergency_contact(email: &str) -> Option<&'static str> {
    (email == "kofi.diallo@mzgroupe.ci").then_some("Aïssata Diallo · +225 05 44 33 22 11")
}
