use crate::modules::auth::{Role, User};
use crate::modules::teams::policies::TeamPolicy;

/// M30 « Créer une équipe » : le responsable devient membre, les membres héritent du rôle par
/// défaut.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(TeamPolicy::create))]
pub struct StoreTeam {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        label = "nom de l'équipe"
    )]
    pub name: String,
    #[validate(max_length(500).message("core.validation.max_length?max=:max"), label = "description")]
    pub description: Option<String>,
    #[validate(max_length(50).message("core.validation.max_length?max=:max"))]
    pub icon: Option<String>,
    #[validate(exists(User::id).message("core.validation.exists"))]
    #[specta(type = Option<specta_typescript::Number>)]
    pub lead_id: Option<u64>,
    #[validate(exists(Role::id).message("core.validation.exists"))]
    #[specta(type = Option<specta_typescript::Number>)]
    pub default_role_id: Option<u64>,
    #[serde(default)]
    #[validate(
        bail,
        max_items(500).message("core.validation.max_items?max=:max"),
        each(exists(User::id).message("core.validation.exists"))
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub member_ids: Vec<u64>,
}

/// M31 « Modifier l'équipe » : le responsable est choisi parmi les membres.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(TeamPolicy::update_team, route("team")))]
pub struct UpdateTeam {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        label = "nom de l'équipe"
    )]
    pub name: String,
    #[validate(max_length(500).message("core.validation.max_length?max=:max"), label = "description")]
    pub description: Option<String>,
    #[validate(max_length(50).message("core.validation.max_length?max=:max"))]
    pub icon: Option<String>,
    #[validate(exists(User::id).message("core.validation.exists"))]
    #[specta(type = Option<specta_typescript::Number>)]
    pub lead_id: Option<u64>,
    #[validate(exists(Role::id).message("core.validation.exists"))]
    #[specta(type = Option<specta_typescript::Number>)]
    pub default_role_id: Option<u64>,
}

/// M32 « Ajouter des membres ».
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(TeamPolicy::manage_team_members, route("team")))]
pub struct AddTeamMembers {
    #[validate(
        bail,
        required.message("teams.members.selection_required"),
        max_items(500).message("core.validation.max_items?max=:max"),
        each(exists(User::id).message("core.validation.exists"))
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub user_ids: Vec<u64>,
}

/// M34 : le nom de l'équipe recopié en majuscules (RG-11).
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(TeamPolicy::delete))]
pub struct DestroyTeam {
    #[validate(
        required.message("teams.team.confirmation_mismatch"),
        max_length(100).message("core.validation.max_length?max=:max")
    )]
    pub confirmation: String,
}

/// `GET /admin/teams/candidates?q=…&team=…` : les comptes proposés par M30 et M32 (ceux de
/// l'équipe `team` exclus).
#[laravel::query]
#[derive(specta::Type)]
pub struct TeamCandidates {
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub q: Option<String>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub team: Option<u64>,
}

/// `GET /admin/teams/icons?q=…` : la recherche d'icônes de M30 et M31 (D-122).
#[laravel::query]
#[derive(specta::Type)]
pub struct TeamIconSearch {
    #[validate(max_length(50).message("core.validation.max_length?max=:max"))]
    pub q: Option<String>,
}

/// `GET /admin/teams?created=…` : l'équipe que M30 vient de créer (E30).
#[laravel::query]
#[derive(specta::Type)]
pub struct TeamsIndexQuery {
    #[specta(type = Option<specta_typescript::Number>)]
    pub created: Option<u64>,
}
