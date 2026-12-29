use super::switch_lead;
use crate::modules::core::audit::Origin;
use crate::modules::teams::models::{Team, TeamMember};

/// « Ajouter à une équipe » en responsable : le membre `user_id` remplace l'ancien responsable
/// (RG-24 : un seul par équipe). Rien ne change s'il l'est déjà.
pub async fn handle(team: &Team, user_id: u64, origin: &Origin) -> laravel::Result<()> {
    let current = team.lead().await?;
    if current.as_ref().is_some_and(|lead| lead.user_id == user_id) {
        return Ok(());
    }
    let Some(member) = TeamMember::query()
        .filter(TeamMember::team_id.eq(team.id) & TeamMember::user_id.eq(user_id))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };
    switch_lead(team, &current, &Some(member), origin).await
}
