//! Les icônes des équipes (D-122) : la bibliothèque Lucide, cherchée sur Iconify par le serveur.
//! Les suggestions de M30/M31 sont livrées avec l'application (`icons/suggestions.json`, tiré de
//! Lucide, licence ISC) : elles s'affichent même quand Iconify ne répond pas.

use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::Duration;

use laravel::http::client;
use serde::Deserialize;

use crate::modules::teams::contracts::TeamIcon;
use crate::modules::teams::svg;

/// La seule bibliothèque proposée, pour garder l'unité visuelle du design system.
pub const LIBRARY: &str = "lucide";

/// Les suggestions, dans l'ordre du sélecteur.
pub const SUGGESTIONS: [&str; 20] = [
    "lucide:crown",
    "lucide:landmark",
    "lucide:code-xml",
    "lucide:handshake",
    "lucide:life-buoy",
    "lucide:heart-handshake",
    "lucide:truck",
    "lucide:shopping-cart",
    "lucide:briefcase",
    "lucide:megaphone",
    "lucide:headset",
    "lucide:users",
    "lucide:calculator",
    "lucide:factory",
    "lucide:graduation-cap",
    "lucide:scale",
    "lucide:wrench",
    "lucide:package",
    "lucide:building-2",
    "lucide:globe",
];

/// L'icône d'une équipe qui n'en a pas choisi.
pub const DEFAULT: &str = "lucide:users";

/// Les résultats d'une recherche, au plus.
const LIMIT: usize = 40;

static BUNDLED: LazyLock<HashMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("icons/suggestions.json")).expect("icons/suggestions.json"));

/// Une icône livrée avec l'application (une suggestion), sous son nom complet ou court.
pub fn bundled(name: &str) -> Option<TeamIcon> {
    let name = full_name(name);
    let body = BUNDLED.get(&name)?;
    Some(TeamIcon {
        svg: svg::icon(body, 24, 24)?,
        name,
    })
}

/// Les suggestions de M30/M31.
pub fn suggestions() -> Vec<TeamIcon> {
    SUGGESTIONS.iter().filter_map(|name| bundled(name)).collect()
}

/// L'icône affichée pour une équipe : son dessin stocké, sinon celui livré sous son nom (équipes
/// enregistrées avant D-122), sinon l'icône par défaut.
pub fn shown(name: Option<&str>, stored: Option<&str>) -> TeamIcon {
    match (name, stored) {
        (Some(name), Some(svg)) => TeamIcon {
            name: full_name(name),
            svg: svg.to_owned(),
        },
        (Some(name), None) => bundled(name).unwrap_or_else(default),
        _ => default(),
    }
}

fn default() -> TeamIcon {
    bundled(DEFAULT).expect("l'icône par défaut est livrée")
}

/// `shopping-cart` devient `lucide:shopping-cart` ; un nom déjà complet est gardé.
pub fn full_name(name: &str) -> String {
    match name.contains(':') {
        true => name.to_owned(),
        false => format!("{LIBRARY}:{name}"),
    }
}

/// Iconify n'a pas répondu, ou pas comme prévu.
#[derive(Debug)]
pub struct Unavailable;

fn base_url() -> String {
    std::env::var("ICONIFY_URL").unwrap_or_else(|_| "https://api.iconify.design".to_owned())
}

#[derive(Deserialize)]
struct Found {
    icons: Vec<String>,
}

/// Les icônes Lucide qui répondent à `term`, avec leur dessin (deux appels à Iconify : la
/// recherche, puis les dessins en une fois). Un dessin refusé par `svg` est écarté.
pub async fn search(term: &str) -> Result<Vec<TeamIcon>, Unavailable> {
    let response = client::get(format!("{}/search", base_url()))
        .query([("query", term), ("prefix", LIBRARY), ("limit", &LIMIT.to_string())])
        .timeout(Duration::from_secs(5))
        .await
        .map_err(|_| Unavailable)?;
    if !response.successful() {
        return Err(Unavailable);
    }
    let found: Found = response.json().map_err(|_| Unavailable)?;
    let names: Vec<&str> = found
        .icons
        .iter()
        .filter_map(|name| name.strip_prefix("lucide:"))
        .take(LIMIT)
        .collect();
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let drawings = drawings(&names).await?;
    Ok(names
        .iter()
        .filter_map(|name| drawings.get(*name).map(|svg| (name, svg)))
        .map(|(name, svg)| TeamIcon {
            name: full_name(name),
            svg: svg.clone(),
        })
        .collect())
}

/// Le dessin d'une icône choisie hors des suggestions, relu à l'enregistrement (jamais celui
/// envoyé par le navigateur). `Ok(None)` : Iconify ne connaît pas ce nom.
pub async fn fetch(name: &str) -> Result<Option<TeamIcon>, Unavailable> {
    if let Some(icon) = bundled(name) {
        return Ok(Some(icon));
    }
    let full = full_name(name);
    let Some(short) = full.strip_prefix("lucide:") else {
        return Ok(None);
    };
    if short.is_empty()
        || !short
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Ok(None);
    }
    Ok(drawings(&[short])
        .await?
        .remove(short)
        .map(|svg| TeamIcon { name: full, svg }))
}

#[derive(Deserialize)]
struct Collection {
    icons: HashMap<String, Drawing>,
    width: Option<u32>,
    height: Option<u32>,
}

#[derive(Deserialize)]
struct Drawing {
    body: String,
    width: Option<u32>,
    height: Option<u32>,
}

/// Les dessins nettoyés de quelques icônes Lucide, par nom court.
async fn drawings(names: &[&str]) -> Result<HashMap<String, String>, Unavailable> {
    let response = client::get(format!("{}/{LIBRARY}.json", base_url()))
        .query([("icons", names.join(","))])
        .timeout(Duration::from_secs(5))
        .await
        .map_err(|_| Unavailable)?;
    if response.status() == 404 {
        return Ok(HashMap::new());
    }
    if !response.successful() {
        return Err(Unavailable);
    }
    let collection: Collection = response.json().map_err(|_| Unavailable)?;
    let (width, height) = (collection.width.unwrap_or(24), collection.height.unwrap_or(24));
    Ok(collection
        .icons
        .into_iter()
        .filter_map(|(name, drawing)| {
            let svg = svg::icon(
                &drawing.body,
                drawing.width.unwrap_or(width),
                drawing.height.unwrap_or(height),
            )?;
            Some((name, svg))
        })
        .collect())
}
