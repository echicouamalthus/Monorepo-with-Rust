use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::Role;
use crate::modules::core::audit::Origin;
use crate::modules::teams::models::Team;

/// M34 : le nom recopié en majuscules (RG-11) ; les membres perdent le rôle hérité, leurs
/// comptes et rôles personnels restent.
pub async fn handle(team: Team, confirmation: &str, origin: &Origin) -> laravel::Result<()> {
    if confirmation.trim() != team.confirmation() {
        invalid!(confirmation => "teams.team.confirmation_mismatch");
    }
    let members = team.members().await?.len();
    let role = match team.default_role_id {
        Some(id) => Role::find(id).await?.map(|role| role.label),
        None => None,
    };
    let (id, name) = (team.id, team.name.clone());
    team.delete().await?;
    origin
        .entry("team.deleted")
        .target("team", id)
        .before(json!({ "name": name, "members": members, "default_role": role }))
        .record()
        .await
}
