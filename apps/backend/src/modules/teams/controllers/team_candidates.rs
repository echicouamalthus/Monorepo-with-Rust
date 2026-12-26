use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::teams::contracts::TeamCandidate;
use crate::modules::teams::policies::TeamPolicy;
use crate::modules::teams::queries::candidates;
use crate::modules::teams::validators::TeamCandidates;

/// `GET /admin/teams/candidates?q=…&team=…` : les comptes proposés par M30 (« Ajouter un
/// membre… ») et M32, sans les membres de `team`.
pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(lookup): Query<TeamCandidates>,
) -> laravel::Result<Json<Vec<TeamCandidate>>> {
    let allowed = match lookup.team {
        Some(_) => TeamPolicy::manage_members(&me).await?,
        None => TeamPolicy::create(&me).await?,
    };
    if !allowed {
        laravel::abort!(403);
    }
    let term = lookup.q.as_deref().map(str::trim).unwrap_or_default();
    Ok(Json(candidates::search(term, lookup.team).await?))
}
