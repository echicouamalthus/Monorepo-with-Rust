use laravel::db;
use laravel::model::create;
use laravel::validation::invalid;
use serde_json::json;

use super::{default_role, icon, may_assign_roles, trimmed};
use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::teams::models::{Team, TeamMember};
use crate::modules::teams::validators::StoreTeam;

/// M30 : l'équipe, son responsable (qui en devient membre) et ses premiers membres.
pub async fn handle(input: StoreTeam, origin: &Origin) -> laravel::Result<(Team, u64)> {
    let name = input.name.trim();
    if Team::name_taken(name, None).await? {
        invalid!(name => "teams.team.name_taken");
    }
    let icon = icon(input.icon.as_deref(), None).await?;
    let role = default_role(input.default_role_id).await?;
    if role.is_some() && !may_assign_roles(origin).await? {
        invalid!(default_role_id => "teams.team.assign_required");
    }
    let mut member_ids = input.member_ids.clone();
    member_ids.extend(input.lead_id);
    member_ids.sort_unstable();
    member_ids.dedup();
    let lead = match input.lead_id {
        Some(id) => User::find(id).await?,
        None => None,
    };

    db::transaction(async |_| {
        let team = create!(Team {
            name,
            description: trimmed(input.description.as_deref()),
            icon: icon.as_ref().map(|icon| icon.name.as_str()),
            icon_svg: icon.as_ref().map(|icon| icon.svg.as_str()),
            default_role_id: role.as_ref().map(|role| role.id),
        })
        .await?;
        for user_id in &member_ids {
            create!(TeamMember {
                team_id: team.id,
                user_id: *user_id,
                is_lead: Some(*user_id) == input.lead_id,
            })
            .await?;
        }
        origin
            .entry("team.created")
            .target("team", team.id)
            .after(json!({
                "name": team.name,
                "default_role": role.as_ref().map(|role| &role.label),
                "lead": lead.as_ref().map(|lead| &lead.name),
                "members": member_ids.len(),
            }))
            .record()
            .await?;
        Ok((team, member_ids.len() as u64))
    })
    .await
}
