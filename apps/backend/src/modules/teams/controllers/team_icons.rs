use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::teams::contracts::TeamIconResults;
use crate::modules::teams::icons;
use crate::modules::teams::policies::TeamPolicy;
use crate::modules::teams::validators::TeamIconSearch;

/// `GET /admin/teams/icons?q=…` : la recherche du sélecteur d'icône de M30 et M31 (D-122).
/// Seul le mot cherché part chez Iconify. Moins de deux lettres : les suggestions.
pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(search): Query<TeamIconSearch>,
) -> laravel::Result<Json<TeamIconResults>> {
    if !(TeamPolicy::create(&me).await? || TeamPolicy::update(&me).await?) {
        laravel::abort!(403);
    }
    let term = search.q.as_deref().map(str::trim).unwrap_or_default();
    if term.chars().count() < 2 {
        return Ok(Json(TeamIconResults {
            icons: icons::suggestions(),
            available: true,
        }));
    }
    Ok(Json(match icons::search(term).await {
        Ok(found) => TeamIconResults {
            icons: found,
            available: true,
        },
        Err(_) => TeamIconResults {
            icons: icons::suggestions(),
            available: false,
        },
    }))
}
