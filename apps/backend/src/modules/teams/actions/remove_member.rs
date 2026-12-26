use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::teams::models::{Team, TeamMember};

/// M33 : le membre perd le rôle hérité de l'équipe (RG-07), pas son compte ni ses rôles
/// personnels. Le responsable ne se retire pas tant qu'un autre n'est pas désigné (RG-24).
pub async fn handle(team: &Team, user: &User, origin: &Origin) -> laravel::Result<()> {
    let Some(member) = TeamMember::query()
        .filter(TeamMember::team_id.eq(team.id) & TeamMember::user_id.eq(user.id))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };
    if member.is_lead {
        invalid!(user => "teams.team.lead_required");
    }
    member.delete().await?;
    origin
        .entry("team.member_removed")
        .target("team", team.id)
        .before(json!({ "member": user.name, "user_id": user.id }))
        .record()
        .await
}
