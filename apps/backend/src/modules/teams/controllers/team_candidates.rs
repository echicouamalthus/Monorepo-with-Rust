use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::teams::contracts::TeamCandidate;
use crate::modules::teams::models::Team;
use crate::modules::teams::policies::TeamPolicy;
use crate::modules::teams::queries::candidates;
use crate::modules::teams::validators::TeamCandidates;

/// `GET /admin/teams/candidates?q=…&team=…` : les comptes proposés par M30 (« Ajouter un
/// membre… ») et M32, sans les membres de `team`.
pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(lookup): Query<TeamCandidates>,
) -> laravel::Result<Json<Vec<TeamCandidate>>> {
    match lookup.team {
        Some(id) => {
            let team = Team::find_or_fail(id).await?;
            me.authorize(TeamPolicy::manage_team_members, &team).await?;
        }
        None if !TeamPolicy::create(&me).await? => laravel::abort!(403),
        None => {}
    }
    let term = lookup.q.as_deref().map(str::trim).unwrap_or_default();
    Ok(Json(candidates::search(term, lookup.team).await?))
}
