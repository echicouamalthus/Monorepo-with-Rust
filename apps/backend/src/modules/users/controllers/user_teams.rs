//! S21 · Équipes : les équipes du compte et « Ajouter à une équipe ».

use laravel::inertia::Page;
use laravel::validation::ValidRequest;
use std::collections::HashSet;

use laravel::prelude::*;

use crate::modules::auth::authz::{team_reach, user_can};
use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::Capability;
use crate::modules::core::authz::{CapabilityCatalog, Reach};
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;
use crate::modules::teams::TeamsCapability;
use crate::modules::teams::actions::{add_members, make_lead};
use crate::modules::teams::models::Team;
use crate::modules::teams::policies::TeamPolicy;
use crate::modules::teams::queries::{memberships, teams};
use crate::modules::users::contracts::{TeamChoice, TeamMembershipRow, UserFile, UsersTeamsProps};
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::queries::role_rights;
use crate::modules::users::queries::user_file::{self, Tab};
use crate::modules::users::validators::JoinTeam;

/// `GET /admin/users/{user}/teams`
pub async fn index(
    Authenticated(me): Authenticated<User>,
    user: User,
    session: Session,
    catalog: Inject<CapabilityCatalog>,
) -> laravel::Result<Page> {
    me.authorize(UserPolicy::view, &user).await?;
    let file = user_file::build(&me, &user, Tab::Teams, Some(&session.id())).await?;
    Ok(contracts::render(teams_props(&me, &user, file, &catalog).await?))
}

/// `POST /admin/users/{user}/teams` : « Ajouter à une équipe » (le droit est vérifié par `JoinTeam`).
pub async fn store(
    Authenticated(me): Authenticated<User>,
    user: User,
    form: ValidRequest<JoinTeam>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    me.authorize(UserPolicy::view, &user).await?;
    let team = Team::find_or_fail(input.team_id).await?;
    me.authorize(TeamPolicy::manage_team_members, &team).await?;
    if input.lead {
        me.authorize(TeamPolicy::update_team, &team).await?;
    }
    let origin = Origin::from_request(&request, Some(me.id));
    add_members::handle(&team, &[user.id], &origin).await?;
    if input.lead {
        make_lead::handle(&team, user.id, &origin).await?;
    }
    Ok(Redirect::back().with(
        "status",
        message("teams.members.added_one", &[("name", &user.name), ("team", &team.name)]),
    ))
}

/// L'onglet Équipes d'une fiche, vue d'administration ou Mon profil (S60).
pub async fn teams_props(
    me: &User,
    user: &User,
    file: UserFile,
    catalog: &CapabilityCatalog,
) -> laravel::Result<UsersTeamsProps> {
    let joined = memberships::of(user.id).await?;
    let current: Vec<u64> = joined.iter().map(|membership| membership.team.id).collect();
    let teams = joined
        .into_iter()
        .map(|membership| TeamMembershipRow {
            id: membership.team.id,
            href: teams::url(&membership.team),
            members: membership.size,
            lead: membership.member.is_lead,
            // Le passage à responsable est la dernière modification de l'appartenance.
            since: membership
                .member
                .is_lead
                .then(|| membership.member.updated_at.to_string()),
            inherited_role: membership.default_role,
            name: membership.team.name,
        })
        .collect();

    let reach = team_reach(me, TeamsCapability::ManageMembers.name()).await?;
    Ok(UsersTeamsProps {
        team_options: team_options(user, &current, &reach, catalog).await?,
        can_join: !file.account && user_can(me, TeamsCapability::ManageMembers.name()).await?,
        can_lead: !file.account && user_can(me, TeamsCapability::Update.name()).await?,
        can_view_team: user_can(me, TeamsCapability::View.name()).await?,
        file,
        teams,
        capability_labels: role_rights::labels(catalog),
    })
}

/// Les autres équipes actives où `me` peut faire entrer quelqu'un (`reach`), avec ce que leur rôle
/// par défaut ajouterait au compte.
async fn team_options(
    user: &User,
    current: &[u64],
    reach: &Reach,
    catalog: &CapabilityCatalog,
) -> laravel::Result<Vec<TeamChoice>> {
    let held_roles = user.roles().get().await?;
    let held: HashSet<String> = role_rights::of(&held_roles, catalog)
        .await?
        .into_values()
        .flatten()
        .collect();
    let mut options = Vec::new();
    for team in memberships::active()
        .await?
        .into_iter()
        .filter(|team| !current.contains(&team.id) && reach.contains(team.id))
    {
        let role = match team.default_role_id {
            Some(id) => Role::find(id).await?,
            None => None,
        };
        let gained = match &role {
            Some(role) => role_rights::of(std::slice::from_ref(role), catalog)
                .await?
                .remove(&role.id)
                .unwrap_or_default()
                .into_iter()
                .filter(|capability| !held.contains(capability))
                .collect(),
            None => Vec::new(),
        };
        options.push(TeamChoice {
            id: team.id,
            name: team.name,
            default_role: role.map(|role| role.label),
            gained,
        });
    }
    Ok(options)
}
