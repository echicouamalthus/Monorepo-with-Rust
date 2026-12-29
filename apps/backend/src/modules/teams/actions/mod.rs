//! Ce que font M30 à M34, une fois les droits vérifiés par la policy.

pub mod add_members;
pub mod create_team;
pub mod delete_team;
pub mod make_lead;
pub mod remove_member;
pub mod update_team;

use laravel::validation::invalid;

use crate::modules::auth::authz::user_can;
use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;
use crate::modules::teams::contracts::TeamIcon;
use crate::modules::teams::icons;
use crate::modules::teams::models::{Team, TeamMember};
use serde_json::json;

/// Le texte saisi, sans espaces autour ; vide devient absent.
fn trimmed(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|text| !text.is_empty())
}

/// L'icône choisie et son dessin (D-122) : celui déjà stocké si elle n'a pas changé, une
/// suggestion livrée, sinon le dessin relu sur Iconify, jamais celui du navigateur.
async fn icon(name: Option<&str>, current: Option<&Team>) -> laravel::Result<Option<TeamIcon>> {
    let Some(name) = trimmed(name) else {
        return Ok(None);
    };
    if let Some(team) = current
        && team.icon.as_deref().map(icons::full_name) == Some(icons::full_name(name))
    {
        return Ok(Some(icons::shown(team.icon.as_deref(), team.icon_svg.as_deref())));
    }
    match icons::fetch(name).await {
        Ok(Some(icon)) => Ok(Some(icon)),
        Ok(None) => invalid!(icon => "core.validation.one_of"),
        Err(_) => invalid!(icon => "teams.icon.unavailable"),
    }
}

/// D-123 : donner les droits d'un rôle par une équipe (choisir son rôle par défaut, y faire
/// entrer quelqu'un) demande aussi le droit d'attribuer des rôles, déclaré par `users`.
const ASSIGN_ROLES: &str = "rbac.assign";

pub async fn may_assign_roles(origin: &Origin) -> laravel::Result<bool> {
    let Some(actor_id) = origin.actor_id else {
        return Ok(true);
    };
    match User::find(actor_id).await? {
        Some(actor) => user_can(&actor, ASSIGN_ROLES).await,
        None => Ok(false),
    }
}

/// Le rôle par défaut choisi : jamais un rôle super, que tout membre recevrait en entrant dans
/// l'équipe sans que personne ne lui attribue.
async fn default_role(id: Option<u64>) -> laravel::Result<Option<Role>> {
    let Some(id) = id else {
        return Ok(None);
    };
    match Role::find(id).await? {
        Some(role) if role.is_super => invalid!(default_role_id => "teams.team.super_role"),
        Some(role) => Ok(Some(role)),
        None => invalid!(default_role_id => "core.validation.exists"),
    }
}

/// Le responsable passe de `current` à `new` (un membre), avec son entrée `team.lead_changed`.
pub(super) async fn switch_lead(
    team: &Team,
    current: &Option<TeamMember>,
    new: &Option<TeamMember>,
    origin: &Origin,
) -> laravel::Result<()> {
    TeamMember::query()
        .filter(TeamMember::team_id.eq(team.id))
        .update()
        .is_lead(false)
        .await?;
    if let Some(lead) = new {
        TeamMember::query()
            .filter(TeamMember::id.eq(lead.id))
            .update()
            .is_lead(true)
            .await?;
    }
    origin
        .entry("team.lead_changed")
        .target("team", team.id)
        .before(json!({ "lead": lead_name(current).await? }))
        .after(json!({
            "lead": lead_name(new).await?,
            "user_id": new.as_ref().map(|lead| lead.user_id),
        }))
        .record()
        .await
}

async fn lead_name(member: &Option<TeamMember>) -> laravel::Result<Option<String>> {
    Ok(match member {
        Some(member) => User::find(member.user_id).await?.map(|user| user.name),
        None => None,
    })
}
