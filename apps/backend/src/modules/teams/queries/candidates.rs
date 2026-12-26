use std::collections::HashMap;

use crate::modules::auth::{User, UserStatus};
use crate::modules::teams::contracts::TeamCandidate;
use crate::modules::teams::models::{Team, TeamMember};

/// Comptes proposés d'un coup, sans faire défiler.
const SHOWN: u64 = 8;

/// Les comptes non désactivés dont le nom ou l'adresse contient `term`, hors membres de
/// `excluded` (M32 masque les membres actuels), avec leurs équipes.
pub async fn search(term: &str, excluded: Option<u64>) -> laravel::Result<Vec<TeamCandidate>> {
    let members: Vec<u64> = match excluded {
        Some(team_id) => TeamMember::query()
            .filter(TeamMember::team_id.eq(team_id))
            .get()
            .await?
            .into_iter()
            .map(|member| member.user_id)
            .collect(),
        None => Vec::new(),
    };
    let mut query = User::query().filter(User::status.ne(UserStatus::Deactivated));
    if !term.is_empty() {
        query = query.filter(User::name.contains(term) | User::email.contains(term));
    }
    if !members.is_empty() {
        query = query.filter(User::id.is_not_in(&members));
    }
    let users = query
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .limit(SHOWN)
        .get()
        .await?;

    let ids: Vec<u64> = users.iter().map(|user| user.id).collect();
    let memberships = if ids.is_empty() {
        Vec::new()
    } else {
        TeamMember::query()
            .filter(TeamMember::user_id.is_in(&ids))
            .get()
            .await?
    };
    let team_ids: Vec<u64> = memberships.iter().map(|member| member.team_id).collect();
    let teams: HashMap<u64, String> = if team_ids.is_empty() {
        HashMap::new()
    } else {
        Team::query()
            .filter(Team::id.is_in(&team_ids))
            .get()
            .await?
            .into_iter()
            .map(|team| (team.id, team.name))
            .collect()
    };

    Ok(users
        .into_iter()
        .map(|user| {
            let mut names: Vec<String> = memberships
                .iter()
                .filter(|member| member.user_id == user.id)
                .filter_map(|member| teams.get(&member.team_id).cloned())
                .collect();
            names.sort();
            TeamCandidate {
                id: user.id,
                avatar_url: user.avatar_path.as_ref().map(|path| format!("/storage/{path}")),
                status: user.status,
                teams: names,
                name: user.name,
                email: user.email,
            }
        })
        .collect())
}
