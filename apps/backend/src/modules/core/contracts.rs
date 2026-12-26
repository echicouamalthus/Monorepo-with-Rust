//! Contrats avec le front : les props envoyées aux pages et les formulaires reçus.
//!
//! Chaque module déclare ses types dans son `contracts.rs` (props de pages) et sur ses
//! validators (formulaires), avec `#[derive(specta::Type)]`. La commande
//! `laravel contracts:export` les écrit en TypeScript dans `packages/contracts/src/generated.ts` ;
//! `tests/contracts.rs` échoue si ce fichier n'est plus à jour.
//!
//! Specta refuse les `u64` (un `number` JS perd en précision au-delà de 2^53) : chaque id
//! porte `#[specta(type = Number)]`, risque accepté explicitement. Les dates (`Timestamp`)
//! sont des chaînes ISO 8601 : `#[specta(type = String)]`.

use laravel::inertia::{self, Page};
use laravel::pagination::Paginator;
use serde::Serialize;
use specta::{Type, Types};
use specta_typescript::{Number, Typescript};

/// Les props d'une page Inertia : le nom du composant voyage avec son type.
pub trait PageProps: Serialize + Type {
    /// `"blog/posts/edit"` → `src/modules/blog/ui/pages/posts/edit.vue`.
    const COMPONENT: &'static str;
}

/// `inertia::render(P::COMPONENT, props)` : impossible de se tromper de page.
pub fn render<P: PageProps>(props: P) -> Page {
    inertia::render(P::COMPONENT, props)
}

/// Une page de liste, au format attendu par `core/ui/components/Pagination.vue`.
#[derive(Debug, Serialize, Type)]
pub struct PageOf<T> {
    pub data: Vec<T>,
    #[specta(type = Number)]
    pub current_page: u64,
    #[specta(type = Number)]
    pub last_page: u64,
    #[specta(type = Number)]
    pub total: u64,
    /// Rang du premier et du dernier élément affichés (« 1–7 sur 48 ») ; 0 si la liste est vide.
    #[specta(type = Number)]
    pub from: u64,
    #[specta(type = Number)]
    pub to: u64,
    pub prev_url: Option<String>,
    pub next_url: Option<String>,
    /// Les boutons numérotés, dans l'ordre ; `page: None` marque une ellipse.
    pub links: Vec<PageLink>,
}

/// Un bouton de page de la pagination (maquette : Page Button).
#[derive(Debug, PartialEq, Serialize, Type)]
pub struct PageLink {
    #[specta(type = Option<Number>)]
    pub page: Option<u64>,
    pub url: Option<String>,
    pub active: bool,
}

impl<T> PageOf<T> {
    pub fn new<M>(page: &Paginator<M>, row: impl Fn(&M) -> T) -> Self {
        Self::with_data(page, page.items().iter().map(row).collect())
    }

    /// Quand les lignes se construisent à part (requêtes groupées) : `data` suit l'ordre de `page`.
    pub fn with_data<M>(page: &Paginator<M>, data: Vec<T>) -> Self {
        let current = page.current_page();
        let from = if data.is_empty() {
            0
        } else {
            (current - 1) * page.per_page() + 1
        };
        let to = if data.is_empty() {
            0
        } else {
            from + data.len() as u64 - 1
        };
        let links = page_numbers(current, page.last_page())
            .into_iter()
            .map(|number| PageLink {
                page: number,
                url: number.map(|n| page.url(n)),
                active: number == Some(current),
            })
            .collect();
        Self {
            data,
            current_page: current,
            last_page: page.last_page(),
            total: page.total(),
            from,
            to,
            prev_url: page.previous_page_url(),
            next_url: page.next_page_url(),
            links,
        }
    }
}

/// La première, la dernière, et trois pages autour de la courante ; une ellipse (`None`) pour un
/// saut de plus d'une page, sinon la page manquante elle-même.
fn page_numbers(current: u64, last: u64) -> Vec<Option<u64>> {
    let start = current.saturating_sub(1).min(last.saturating_sub(2)).max(1);
    let end = (current + 1).max(3).min(last);
    let mut pages = vec![1];
    pages.extend(start..=end);
    pages.push(last);
    pages.sort_unstable();
    pages.dedup();

    let mut numbers = Vec::new();
    let mut previous = 0;
    for page in pages {
        match page - previous {
            1 => {}
            2 => numbers.push(Some(previous + 1)),
            _ => numbers.push(None),
        }
        numbers.push(Some(page));
        previous = page;
    }
    numbers
}

#[cfg(test)]
mod tests {
    use super::page_numbers;

    fn show(current: u64, last: u64) -> String {
        page_numbers(current, last)
            .iter()
            .map(|n| n.map_or("…".to_owned(), |n| n.to_string()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn les_pages_numerotees_suivent_la_maquette() {
        assert_eq!(show(1, 1), "1");
        assert_eq!(show(1, 2), "1 2");
        assert_eq!(show(1, 5), "1 2 3 4 5");
        assert_eq!(show(1, 6), "1 2 3 … 6");
        assert_eq!(show(3, 5), "1 2 3 4 5");
        assert_eq!(show(5, 9), "1 … 4 5 6 … 9");
        assert_eq!(show(9, 9), "1 … 7 8 9");
        assert_eq!(show(2, 4), "1 2 3 4");
    }
}

/// Une page sans props propres (seulement les props partagées).
#[derive(Debug, Default, Serialize, Type)]
pub struct NoProps {}

/// La collection des types à exporter, remplie par chaque module (`contracts::register`).
#[derive(Default)]
pub struct Contracts {
    types: Types,
    /// `(composant, nom du type TS de ses props)`, pour la table `Pages`.
    pages: Vec<(&'static str, &'static str)>,
    capabilities: Vec<&'static str>,
}

impl Contracts {
    /// Une page : son type de props, et sa ligne dans la table `Pages`.
    pub fn page<P: PageProps>(&mut self) -> &mut Self {
        self.types.register_mut::<P>();
        self.pages.push((P::COMPONENT, short_name::<P>()));
        self
    }

    /// Un autre type : formulaire, props partagées…
    pub fn add<T: Type>(&mut self) -> &mut Self {
        self.types.register_mut::<T>();
        self
    }

    /// Les capabilities déclarées par les modules, exportées en union de chaînes.
    pub fn capabilities(&mut self, names: impl IntoIterator<Item = &'static str>) -> &mut Self {
        self.capabilities.extend(names);
        self
    }

    /// Le contenu de `generated.ts`.
    pub fn typescript(&self) -> Result<String, specta_typescript::Error> {
        let types = Typescript::default()
            .header("// Généré par `laravel contracts:export` depuis les types Rust des modules. Ne pas modifier.")
            .export(&self.types, specta_serde::Format)?;

        let mut pages = self.pages.clone();
        pages.sort_unstable();
        let pages: String = pages
            .iter()
            .map(|(component, props)| format!("    '{component}': {props};\n"))
            .collect();
        let mut capabilities = self.capabilities.clone();
        capabilities.sort_unstable();
        let capabilities = capabilities
            .iter()
            .map(|name| format!("'{name}'"))
            .collect::<Vec<_>>()
            .join(" | ");

        Ok(format!(
            "{}\n\n/** Une capability déclarée par un module (`<domaine>.<action>`). */\nexport type Capability = {capabilities};\n\n/** Chaque page Inertia et le type de ses props. */\nexport type Pages = {{\n{pages}}};\n",
            types.trim_end()
        ))
    }
}

/// `app::modules::blog::contracts::PostsIndexProps` → `PostsIndexProps`.
fn short_name<T>() -> &'static str {
    let name = std::any::type_name::<T>();
    name.rsplit("::").next().unwrap_or(name)
}

/// `core/site/home` : la vitrine `/` (zone site, S00).
#[derive(Debug, Serialize, Type)]
pub struct SiteHomeProps {
    /// L'espace de l'utilisateur connecté (`/admin` ou `/app`), `null` pour un invité.
    pub space: Option<String>,
    /// Les atouts présentés à droite (aucune liste écrite en dur dans le front, D-105).
    pub features: Vec<SiteFeature>,
}

/// Un choix de la bascule de langue : code (`fr`) et libellé affiché (`FR`).
#[derive(Debug, Serialize, Type)]
pub struct LocaleOption {
    pub value: String,
    pub label: String,
}

/// Un atout de la vitrine : icône Lucide, clés du titre et de la phrase.
#[derive(Debug, Serialize, Type)]
pub struct SiteFeature {
    pub icon: String,
    pub title: String,
    pub text: String,
}

impl PageProps for SiteHomeProps {
    const COMPONENT: &'static str = "core/site/home";
}

/// `core/home` (zone app, S09) : raccourcis et tâches du jour. Valeurs de la maquette tant que
/// les modules métier et les widgets (T7-06) n'existent pas (D-116) ; un clic annonce « Bientôt ».
#[derive(Debug, Default, Serialize, Type)]
pub struct HomeProps {
    /// Icône Lucide, clés du nom du module et de sa phrase.
    pub shortcuts: Vec<SiteFeature>,
    pub tasks: Vec<HomeTask>,
}

/// Une tâche du jour : son titre (une donnée, pas une clé), la clé de l'échéance et sa couleur.
#[derive(Debug, Serialize, Type)]
pub struct HomeTask {
    pub title: String,
    pub due: String,
    /// `danger` (en retard ou à l'heure dite), `warning` (aujourd'hui) ou `muted`.
    pub tone: String,
}

impl PageProps for HomeProps {
    const COMPONENT: &'static str = "core/home";
}

/// `core/admin/home` (zone admin).
#[derive(Debug, Default, Serialize, Type)]
pub struct AdminHomeProps {}

impl PageProps for AdminHomeProps {
    const COMPONENT: &'static str = "core/admin/home";
}

/// L'écran 403 (E05) : le titre du module refusé, la permission qui manque et les rôles actuels
/// (« La permission « Rôles · Voir » est requise. Vos rôles actuels (Support, Lecteur)… »).
#[derive(Debug, Serialize, Type)]
pub struct DeniedScreen {
    pub title: String,
    /// La ressource du droit manquant et sa colonne (« Voir »), ou son libellé hors colonnes.
    pub resource: String,
    pub permission: String,
    pub roles: Vec<String>,
    /// Le droit qui manque (`rbac.view`), l'adresse refusée et le nom de l'écran (clés jointes
    /// par `|`) : ce qu'envoie la demande d'accès M06 (D-120).
    pub capability: String,
    pub path: String,
    pub screen: String,
}

/// `core/error` : props envoyées par le framework (`HandleInertiaRequests::error_page`),
/// décrites ici pour que la page soit typée comme les autres.
#[derive(Debug, Serialize, Type)]
pub struct ErrorProps {
    pub error: HttpError,
}

#[derive(Debug, Serialize, Type)]
pub struct HttpError {
    pub status: u16,
    pub message: String,
}

impl PageProps for ErrorProps {
    const COMPONENT: &'static str = "core/error";
}

pub fn register(contracts: &mut Contracts) {
    contracts
        .add::<super::validators::UpdateTheme>()
        .add::<super::validators::UpdateLocale>()
        .page::<SiteHomeProps>()
        .page::<HomeProps>()
        .page::<AdminHomeProps>()
        .page::<ErrorProps>();
}

/// Une notification de la cloche : icône Lucide, clés du titre et du détail, non lue.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ShellNotification {
    pub icon: String,
    pub title: String,
    pub detail: String,
    pub unread: bool,
}
