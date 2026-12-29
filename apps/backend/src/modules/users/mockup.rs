//! Valeurs de la maquette sans donnée derrière (D-116) : âge du mot de passe, villes
//! des adresses IP et champs personnalisés. Réunies ici pour disparaître d'un bloc quand elles existeront.

/// « Mot de passe · Changé il y a 42 jours » : aucune date de changement n'est encore gardée.
pub const PASSWORD_AGE_DAYS: i64 = 42;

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
