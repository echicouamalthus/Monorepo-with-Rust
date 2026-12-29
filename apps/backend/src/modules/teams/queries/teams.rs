use std::collections::HashMap;

use crate::modules::auth::authz::{team_access, user_can};
use crate::modules::auth::{Role, RoleCapability, User, UserStatus};
use crate::modules::core::authz::Capability;
use crate::modules::core::authz::Reach;
use crate::modules::teams::TeamsCapability;
use crate::modules::teams::contracts::{
    TeamAbilities, TeamCard, TeamDetail, TeamFace, TeamFormOptions, TeamMemberRole, TeamMemberRow, TeamPersonOption,
    TeamRole,
};
use crate::modules::teams::icons;
use crate::modules::teams::models::{Team, TeamMember};

/// Visages de la pile d'avatars d'une carte (« +6 » pour les autres).
const FACES: usize = 3;

fn avatar(user: &User) -> Option<String> {
    user.avatar_path.as_ref().map(|path| format!("/storage/{path}"))
}

pub fn url(team: &Team) -> String {
    format!("/admin/teams/{}", team.id)
}

/// Les rôles `ids` avec leur nombre de permissions.
pub async fn roles(ids: &[u64]) -> laravel::Result<HashMap<u64, TeamRole>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let granted = RoleCapability::query()
        .filter(RoleCapability::role_id.is_in(ids))
        .get()
        .await?;
    Ok(Role::query()
        .filter(Role::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|role| {
            let permissions = granted.iter().filter(|right| right.role_id == role.id).count() as u64;
            (
                role.id,
                TeamRole {
                    id: role.id,
                    label: role.label,
                    is_system: role.is_system,
                    permissions,
                },
            )
        })
        .collect())
}

/// Les icônes, les rôles qu'une équipe peut donner (pas un rôle super) et les comptes qui
/// peuvent être responsables (tous, sauf les comptes désactivés).
pub async fn form_options() -> laravel::Result<TeamFormOptions> {
    let ids: Vec<u64> = Role::query()
        .filter(Role::is_super.eq(false))
        .get()
        .await?
        .into_iter()
        .map(|role| role.id)
        .collect();
    let mut roles: Vec<TeamRole> = roles(&ids).await?.into_values().collect();
    roles.sort_by_key(|role| sort_key(&role.label));
    let people = User::query()
        .filter(User::status.ne(UserStatus::Deactivated))
        .order_by(User::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|user| TeamPersonOption {
            id: user.id,
            name: user.name,
        })
        .collect();
    Ok(TeamFormOptions {
        icons: icons::suggestions(),
        roles,
        people,
    })
}

/// Les droits de `me` ; sur S31 (`team`), ceux que sa portée lui laisse sur cette équipe.
pub async fn abilities(me: &User, team: Option<&Team>) -> laravel::Result<TeamAbilities> {
    let within = async |capability: TeamsCapability| match team {
        Some(team) => Ok::<bool, laravel::Error>(team_access(me, capability.name(), team.id).await?.allowed()),
        None => user_can(me, capability.name()).await,
    };
    Ok(TeamAbilities {
        create: user_can(me, TeamsCapability::Create.name()).await?,
        update: within(TeamsCapability::Update).await?,
        manage_members: within(TeamsCapability::ManageMembers).await?,
        delete: user_can(me, TeamsCapability::Delete.name()).await?,
    })
}

/// Les membres d'une équipe, responsable d'abord puis par ordre d'arrivée.
fn ordered(mut members: Vec<TeamMember>) -> Vec<TeamMember> {
    members.sort_by_key(|member| (!member.is_lead, member.created_at, member.id));
    members
}

async fn users_by_id(ids: &[u64]) -> laravel::Result<HashMap<u64, User>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(User::query()
        .filter(User::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user))
        .collect())
}

/// S30 : les équipes de `reach` (portée de `teams.view`), dans l'ordre de création, et le
/// nombre de comptes qui sont dans au moins une d'elles.
pub async fn cards(reach: &Reach) -> laravel::Result<(Vec<TeamCard>, u64)> {
    let mut query = Team::query().order_by(Team::created_at.asc()).order_by(Team::id.asc());
    if let Some(ids) = reach.ids() {
        query = query.filter(Team::id.is_in(ids));
    }
    let teams = query.get().await?;
    let team_ids: Vec<u64> = teams.iter().map(|team| team.id).collect();
    let memberships = TeamMember::query()
        .filter(TeamMember::team_id.is_in(&team_ids))
        .get()
        .await?;
    let mut user_ids: Vec<u64> = memberships.iter().map(|member| member.user_id).collect();
    user_ids.sort_unstable();
    user_ids.dedup();
    let users = users_by_id(&user_ids).await?;
    let role_ids: Vec<u64> = teams.iter().filter_map(|team| team.default_role_id).collect();
    let roles = roles(&role_ids).await?;

    let cards = teams
        .iter()
        .map(|team| {
            let members = ordered(
                memberships
                    .iter()
                    .filter(|member| member.team_id == team.id)
                    .cloned()
                    .collect(),
            );
            let lead = members
                .iter()
                .find(|member| member.is_lead)
                .and_then(|member| users.get(&member.user_id))
                .map(|user| user.name.clone());
            TeamCard {
                id: team.id,
                name: team.name.clone(),
                description: team.description.clone(),
                icon: icons::shown(team.icon.as_deref(), team.icon_svg.as_deref()),
                members: members.len() as u64,
                default_role: team.default_role_id.and_then(|id| roles.get(&id).cloned()),
                lead,
                faces: members
                    .iter()
                    .filter_map(|member| users.get(&member.user_id))
                    .take(FACES)
                    .map(|user| TeamFace {
                        name: user.name.clone(),
                        avatar_url: avatar(user),
                    })
                    .collect(),
                url: url(team),
            }
        })
        .collect();
    Ok((cards, user_ids.len() as u64))
}

/// S31 : l'équipe, ses membres (responsable d'abord) et leurs rôles personnels.
pub async fn detail(team: &Team) -> laravel::Result<TeamDetail> {
    let members = ordered(team.members().await?);
    let ids: Vec<u64> = members.iter().map(|member| member.user_id).collect();
    let users = users_by_id(&ids).await?;
    let default_role = match team.default_role_id {
        Some(id) => roles(&[id]).await?.remove(&id),
        None => None,
    };
    let mut rows = Vec::new();
    let mut lead = None;
    for member in &members {
        let Some(user) = users.get(&member.user_id) else {
            continue;
        };
        if member.is_lead {
            lead = Some(user.name.clone());
        }
        let mut roles = user.roles().get().await?;
        roles.sort_by(|a, b| b.is_super.cmp(&a.is_super).then_with(|| a.label.cmp(&b.label)));
        rows.push(TeamMemberRow {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            avatar_url: avatar(user),
            is_lead: member.is_lead,
            roles: roles
                .into_iter()
                .map(|role| TeamMemberRole {
                    label: role.label,
                    is_system: role.is_system,
                })
                .collect(),
            status: user.status,
            url: format!("/admin/users/{}", user.id),
        });
    }
    Ok(TeamDetail {
        id: team.id,
        name: team.name.clone(),
        description: team.description.clone(),
        icon: icons::shown(team.icon.as_deref(), team.icon_svg.as_deref()),
        created_at: team.created_at,
        default_role,
        lead_id: members
            .iter()
            .find(|member| member.is_lead)
            .map(|member| member.user_id),
        lead,
        members: rows,
        confirmation: team.confirmation(),
    })
}

/// Minuscules sans accents : « Éditeur » se range avec les E.
fn sort_key(label: &str) -> String {
    label
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}
