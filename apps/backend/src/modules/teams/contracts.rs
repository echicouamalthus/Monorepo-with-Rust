//! Contrats du module `teams` (voir `core::contracts`).

use laravel::time::Timestamp;
use serde::Serialize;
use specta::Type;
use specta_typescript::Number;

use super::validators::{
    AddTeamMembers, DestroyTeam, StoreTeam, TeamCandidates, TeamIconSearch, TeamsIndexQuery, UpdateTeam,
};
use crate::modules::auth::UserStatus;
use crate::modules::core::contracts::{Contracts, PageProps};

/// Le rôle par défaut d'une équipe, ou un rôle proposé par M30 et M31.
#[derive(Debug, Clone, Serialize, Type)]
pub struct TeamRole {
    #[specta(type = Number)]
    pub id: u64,
    pub label: String,
    /// Rôle système : cadenas sur l'étiquette.
    pub is_system: bool,
    /// « (+7 permissions) » de M30.
    #[specta(type = Number)]
    pub permissions: u64,
}

/// L'icône d'une équipe (D-122) : son nom Lucide (`lucide:shopping-cart`) et son dessin SVG,
/// nettoyé par le serveur (`teams::svg`), que la page insère tel quel.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct TeamIcon {
    pub name: String,
    pub svg: String,
}

/// La réponse de `GET /admin/teams/icons` : `available` est faux quand Iconify n'a pas répondu
/// (« Recherche indisponible »).
#[derive(Debug, Serialize, Type)]
pub struct TeamIconResults {
    pub icons: Vec<TeamIcon>,
    pub available: bool,
}

/// Un visage de la pile d'avatars d'une carte.
#[derive(Debug, Serialize, Type)]
pub struct TeamFace {
    pub name: String,
    pub avatar_url: Option<String>,
}

/// Une équipe dans la grille ou la liste de S30.
#[derive(Debug, Serialize, Type)]
pub struct TeamCard {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub icon: TeamIcon,
    #[specta(type = Number)]
    pub members: u64,
    pub default_role: Option<TeamRole>,
    pub lead: Option<String>,
    /// Les trois premiers membres, responsable d'abord ; le reste est compté (« +6 »).
    pub faces: Vec<TeamFace>,
    pub url: String,
}

/// Une personne proposée comme responsable par M30.
#[derive(Debug, Clone, Serialize, Type)]
pub struct TeamPersonOption {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
}

/// Ce que proposent les fenêtres M30 et M31.
#[derive(Debug, Serialize, Type)]
pub struct TeamFormOptions {
    /// Les suggestions du sélecteur d'icône, avant toute recherche (D-122).
    pub icons: Vec<TeamIcon>,
    /// Les rôles qu'une équipe peut donner : jamais un rôle super.
    pub roles: Vec<TeamRole>,
    /// Les comptes qui peuvent être responsables (M30) ; M31 choisit parmi les membres.
    pub people: Vec<TeamPersonOption>,
}

/// Les actions permises à l'utilisateur connecté.
#[derive(Debug, Serialize, Type)]
pub struct TeamAbilities {
    pub create: bool,
    pub update: bool,
    pub manage_members: bool,
    pub delete: bool,
}

/// Une vue de S30 (grille ou liste) et son infobulle (clé).
#[derive(Debug, Serialize, Type)]
pub struct TeamView {
    pub value: String,
    pub label: String,
    pub icon: String,
}

/// Le chiffre à côté d'un onglet du module (« Équipes · 7 »).
#[derive(Debug, Serialize, Type)]
pub struct TeamTabCount {
    pub route: String,
    #[specta(type = Number)]
    pub count: u64,
}

/// `teams/teams/index` (S30, M30, E30).
#[derive(Debug, Serialize, Type)]
pub struct TeamsIndexProps {
    pub teams: Vec<TeamCard>,
    /// Les comptes qui appartiennent à au moins une équipe.
    #[specta(type = Number)]
    pub members: u64,
    pub views: Vec<TeamView>,
    pub form: TeamFormOptions,
    pub can: TeamAbilities,
    /// L'équipe qui vient d'être créée (E30), encadrée dans la grille.
    #[specta(type = Option<Number>)]
    pub created: Option<u64>,
    pub tab_counts: Vec<TeamTabCount>,
}

impl PageProps for TeamsIndexProps {
    const COMPONENT: &'static str = "teams/teams/index";
}

/// Un rôle personnel d'un membre (S31 « Rôles personnels »).
#[derive(Debug, Serialize, Type)]
pub struct TeamMemberRole {
    pub label: String,
    pub is_system: bool,
}

/// Une ligne du tableau des membres de S31.
#[derive(Debug, Serialize, Type)]
pub struct TeamMemberRow {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
    pub is_lead: bool,
    pub roles: Vec<TeamMemberRole>,
    pub status: UserStatus,
    pub url: String,
}

/// Une ligne de « Activité récente » : la phrase (clé) et ses valeurs.
#[derive(Debug, Serialize, Type)]
pub struct TeamActivity {
    #[specta(type = Number)]
    pub id: u64,
    pub phrase: String,
    /// Absent : le système (`audit.actor.system`).
    pub actor: Option<String>,
    pub target: Option<String>,
    pub role: Option<String>,
    #[specta(type = String)]
    pub at: Timestamp,
}

/// L'équipe ouverte dans S31.
#[derive(Debug, Serialize, Type)]
pub struct TeamDetail {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub icon: TeamIcon,
    #[specta(type = String)]
    pub created_at: Timestamp,
    pub default_role: Option<TeamRole>,
    #[specta(type = Option<Number>)]
    pub lead_id: Option<u64>,
    pub lead: Option<String>,
    pub members: Vec<TeamMemberRow>,
    /// Le nom à recopier pour supprimer l'équipe (M34).
    pub confirmation: String,
}

/// `teams/teams/show` (S31, M31 à M34).
#[derive(Debug, Serialize, Type)]
pub struct TeamsShowProps {
    pub team: TeamDetail,
    pub activity: Vec<TeamActivity>,
    /// « Voir dans le journal d'audit » ; absent sans `audit.view`.
    pub audit_url: Option<String>,
    pub form: TeamFormOptions,
    pub can: TeamAbilities,
}

impl PageProps for TeamsShowProps {
    const COMPONENT: &'static str = "teams/teams/show";
}

/// Un compte proposé par M30 (« Ajouter un membre… ») et M32.
#[derive(Debug, Serialize, Type)]
pub struct TeamCandidate {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
    pub status: UserStatus,
    /// « Équipe actuelle : Direction » (ses équipes, par ordre alphabétique).
    pub teams: Vec<String>,
}

pub fn register(contracts: &mut Contracts) {
    contracts
        .page::<TeamsIndexProps>()
        .page::<TeamsShowProps>()
        .add::<TeamCandidate>()
        .add::<TeamIconResults>()
        .add::<TeamIconSearch>()
        .add::<StoreTeam>()
        .add::<UpdateTeam>()
        .add::<AddTeamMembers>()
        .add::<DestroyTeam>()
        .add::<TeamCandidates>()
        .add::<TeamsIndexQuery>();
}
