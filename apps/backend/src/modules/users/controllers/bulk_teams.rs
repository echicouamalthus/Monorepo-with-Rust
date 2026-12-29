//! M29 « Changer d'équipe ».

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::User;
use crate::modules::auth::authz::{team_reach, user_reach};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::Capability;
use crate::modules::core::i18n::message;
use crate::modules::teams::TeamsCapability;
use crate::modules::teams::actions::{add_members, remove_member};
use crate::modules::teams::models::{Team, TeamMember};
use crate::modules::teams::policies::TeamPolicy;
use crate::modules::users::UsersCapability;
use crate::modules::users::validators::BulkChangeTeam;

/// `POST /admin/users/bulk/teams` : les comptes entrent dans l'équipe choisie ; avec `replace`,
/// ils quittent aussi leurs autres équipes, sauf celles qu'ils dirigent (RG-24). Les comptes hors
/// de la portée de `users.view` sont laissés de côté, et « Remplacer » ne retire que des équipes
/// que l'on gère (D-123).
pub async fn store(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<BulkChangeTeam>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let team = Team::find_or_fail(input.team_id).await?;
    me.authorize(TeamPolicy::manage_team_members, &team).await?;
    let seen = user_reach(&me, UsersCapability::View.name()).await?;
    let managed = team_reach(&me, TeamsCapability::ManageMembers.name()).await?;
    let user_ids: Vec<u64> = input.user_ids.iter().copied().filter(|id| seen.contains(*id)).collect();

    let added = add_members::handle(&team, &user_ids, &origin).await?;
    let mut moved: Vec<u64> = added.iter().map(|user| user.id).collect();

    if input.mode == "replace" {
        let users = User::query().filter(User::id.is_in(&user_ids)).get().await?;
        for user in &users {
            let others = TeamMember::query()
                .filter(
                    TeamMember::user_id.eq(user.id) & TeamMember::team_id.ne(team.id) & TeamMember::is_lead.eq(false),
                )
                .get()
                .await?;
            for member in others.into_iter().filter(|member| managed.contains(member.team_id)) {
                let Some(old) = Team::find(member.team_id).await? else {
                    continue;
                };
                remove_member::handle(&old, user, &origin).await?;
                if !moved.contains(&user.id) {
                    moved.push(user.id);
                }
            }
        }
    }

    let done = moved.len();
    let key = match done {
        0 => "users.bulk.nothing_done",
        1 => "users.bulk.team_done_one",
        _ => "users.bulk.team_done_many",
    };
    Ok(Redirect::back().with(
        "status",
        message(key, &[("count", done.to_string()), ("team", team.name.clone())]),
    ))
}
