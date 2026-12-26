use laravel::db;
use laravel::model::update;
use laravel::validation::invalid;
use serde_json::{Map, Value, json};

use super::{default_role, icon, may_assign_roles, trimmed};
use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;
use crate::modules::teams::icons;
use crate::modules::teams::models::{Team, TeamMember};
use crate::modules::teams::validators::UpdateTeam;

/// M31 : nom, description, icône, responsable (un membre) et rôle par défaut. Chaque changement
/// a son entrée au journal (`team.updated`, `team.lead_changed`, `team.default_role_changed`).
pub async fn handle(team: &mut Team, input: UpdateTeam, origin: &Origin) -> laravel::Result<()> {
    let name = input.name.trim();
    if Team::name_taken(name, Some(team.id)).await? {
        invalid!(name => "teams.team.name_taken");
    }
    let icon = icon(input.icon.as_deref(), Some(team)).await?;
    let icon_name = icon.as_ref().map(|icon| icon.name.clone());
    let old_icon = team.icon.as_deref().map(icons::full_name);
    let role = default_role(input.default_role_id).await?;
    let description = trimmed(input.description.as_deref());
    let current_lead = team.lead().await?;
    let new_lead = match input.lead_id {
        Some(id) => match TeamMember::query()
            .filter(TeamMember::team_id.eq(team.id) & TeamMember::user_id.eq(id))
            .first()
            .await?
        {
            Some(member) => Some(member),
            None => invalid!(lead_id => "teams.team.lead_not_member"),
        },
        // RG-24 : une équipe qui a un responsable en garde un.
        None if current_lead.is_some() => invalid!(lead_id => "teams.team.lead_required"),
        None => None,
    };

    let mut before = Map::new();
    let mut after = Map::new();
    let mut changed = |field: &str, old: Value, new: Value| {
        if old != new {
            before.insert(field.to_owned(), old);
            after.insert(field.to_owned(), new);
        }
    };
    changed("name", json!(team.name), json!(name));
    changed("description", json!(team.description), json!(description));
    changed("icon", json!(old_icon), json!(icon_name));
    let old_role = match team.default_role_id {
        Some(id) => Role::find(id).await?,
        None => None,
    };
    let role_changed = old_role.as_ref().map(|role| role.id) != role.as_ref().map(|role| role.id);
    if role_changed && role.is_some() && !may_assign_roles(origin).await? {
        invalid!(default_role_id => "teams.team.assign_required");
    }
    let lead_changed = current_lead.as_ref().map(|lead| lead.user_id) != new_lead.as_ref().map(|lead| lead.user_id);

    db::transaction(async |_| {
        update!(team {
            name,
            description,
            icon: icon_name.as_deref(),
            icon_svg: icon.as_ref().map(|icon| icon.svg.as_str()),
            default_role_id: role.as_ref().map(|role| role.id),
        })
        .await?;
        if !before.is_empty() {
            origin
                .entry("team.updated")
                .target("team", team.id)
                .before(Value::Object(before.clone()))
                .after(Value::Object(after.clone()))
                .record()
                .await?;
        }
        if lead_changed {
            TeamMember::query()
                .filter(TeamMember::team_id.eq(team.id))
                .update()
                .is_lead(false)
                .await?;
            if let Some(lead) = &new_lead {
                TeamMember::query()
                    .filter(TeamMember::id.eq(lead.id))
                    .update()
                    .is_lead(true)
                    .await?;
            }
            origin
                .entry("team.lead_changed")
                .target("team", team.id)
                .before(json!({ "lead": lead_name(&current_lead).await? }))
                .after(json!({
                    "lead": lead_name(&new_lead).await?,
                    "user_id": new_lead.as_ref().map(|lead| lead.user_id),
                }))
                .record()
                .await?;
        }
        if role_changed {
            origin
                .entry("team.default_role_changed")
                .target("team", team.id)
                .before(json!({ "default_role": old_role.as_ref().map(|role| &role.label) }))
                .after(json!({ "default_role": role.as_ref().map(|role| &role.label) }))
                .record()
                .await?;
        }
        Ok(())
    })
    .await
}

async fn lead_name(member: &Option<TeamMember>) -> laravel::Result<Option<String>> {
    Ok(match member {
        Some(member) => User::find(member.user_id).await?.map(|user| user.name),
        None => None,
    })
}
