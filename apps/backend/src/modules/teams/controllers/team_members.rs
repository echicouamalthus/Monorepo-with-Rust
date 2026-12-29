use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::teams::actions::{add_members, remove_member};
use crate::modules::teams::models::Team;
use crate::modules::teams::policies::TeamPolicy;
use crate::modules::teams::queries::teams;
use crate::modules::teams::validators::AddTeamMembers;

/// `POST /admin/teams/{team}/members` (M32).
pub async fn store(
    Authenticated(me): Authenticated<User>,
    team: Team,
    form: ValidRequest<AddTeamMembers>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let added = add_members::handle(&team, &input.user_ids, &Origin::from_request(&request, Some(me.id))).await?;

    let status = match added.as_slice() {
        [one] => message("teams.members.added_one", &[("name", &one.name), ("team", &team.name)]),
        many => message(
            "teams.members.added_many",
            &[("count", &many.len().to_string()), ("team", &team.name)],
        ),
    };
    Ok(Redirect::to(teams::url(&team)).with("status", status))
}

/// `DELETE /admin/teams/{team}/members/{user}` (M33).
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    team: Team,
    user: User,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(TeamPolicy::manage_team_members, &team).await?;
    remove_member::handle(&team, &user, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::to(teams::url(&team)).with(
        "status",
        message("teams.members.removed", &[("name", &user.name), ("team", &team.name)]),
    ))
}
