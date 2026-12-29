//! « Ajouter à une équipe » (S21 · Équipes) et M29 « Changer d'équipe ».

use crate::modules::auth::User;
use crate::modules::teams::models::Team;
use crate::modules::teams::policies::TeamPolicy;

#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(TeamPolicy::manage_members))]
pub struct JoinTeam {
    #[validate(
        required.message("users.bulk.team_required"),
        exists(Team::id).message("core.validation.exists"),
        label = "équipe"
    )]
    #[specta(type = specta_typescript::Number)]
    pub team_id: u64,
    /// Responsable de l'équipe : il remplace l'ancien (M31, droit `teams.update`).
    #[serde(default)]
    pub lead: bool,
}

/// `add` garde les équipes actuelles ; `replace` retire chaque compte des autres équipes, sauf
/// de celles qu'il dirige (RG-24).
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(TeamPolicy::manage_members))]
pub struct BulkChangeTeam {
    #[validate(
        bail,
        required.message("users.bulk.selection_required"),
        max_items(500).message("core.validation.max_items?max=:max"),
        each(exists(User::id).message("core.validation.exists"))
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub user_ids: Vec<u64>,
    #[validate(
        required.message("users.bulk.team_required"),
        exists(Team::id).message("core.validation.exists"),
        label = "équipe"
    )]
    #[specta(type = specta_typescript::Number)]
    pub team_id: u64,
    #[validate(
        required.message("core.validation.required"),
        one_of("add", "replace").message("core.validation.one_of")
    )]
    pub mode: String,
}
