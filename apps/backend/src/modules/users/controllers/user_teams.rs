//! S21 · Équipes : les équipes du compte, tirées de la maquette jusqu'au module Équipes (U4).

use laravel::inertia::Page;
use std::collections::HashSet;

use laravel::prelude::*;

use crate::modules::auth::{Role, User};
use crate::modules::core::authz::CapabilityCatalog;
use crate::modules::core::contracts;
use crate::modules::users::contracts::{TeamChoice, TeamMembershipRow, UserFile, UsersTeamsProps};
use crate::modules::users::mockup;
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::queries::role_rights;
use crate::modules::users::queries::user_file::{self, Tab};

/// `GET /admin/users/{user}/teams`
pub async fn index(
    Authenticated(me): Authenticated<User>,
    user: User,
    session: Session,
    catalog: Inject<CapabilityCatalog>,
) -> laravel::Result<Page> {
    me.authorize(UserPolicy::view, &user).await?;
    let file = user_file::build(&me, &user, Tab::Teams, Some(&session.id())).await?;
    Ok(contracts::render(teams_props(&user, file, &catalog).await?))
}

/// L'onglet Équipes d'une fiche, vue d'administration ou Mon profil (S60).
pub async fn teams_props(user: &User, file: UserFile, catalog: &CapabilityCatalog) -> laravel::Result<UsersTeamsProps> {
    let teams = mockup::membership_of(&user.email)
        .map(|membership| TeamMembershipRow {
            name: membership.team.to_owned(),
            members: mockup::team_size(membership.team),
            lead: membership.lead,
            since: membership.since.map(str::to_owned),
            inherited_role: membership.inherited_role.map(str::to_owned),
        })
        .into_iter()
        .collect();

    Ok(UsersTeamsProps {
        file,
        teams,
        team_options: team_options(user, catalog).await?,
        capability_labels: role_rights::labels(catalog),
    })
}

/// Les autres équipes de la maquette, avec ce que leur rôle par défaut ajouterait au compte.
async fn team_options(user: &User, catalog: &CapabilityCatalog) -> laravel::Result<Vec<TeamChoice>> {
    let current = mockup::team_of(&user.email);
    let held_roles = user.roles().get().await?;
    let held: HashSet<String> = role_rights::of(&held_roles, catalog)
        .await?
        .into_values()
        .flatten()
        .collect();
    let mut options = Vec::new();
    for (team, _) in mockup::TEAM_LIST.iter().filter(|(team, _)| Some(*team) != current) {
        let role = match mockup::team_default_role(team) {
            Some(name) => Role::first_where(Role::name.eq(name)).await?,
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
            name: (*team).to_owned(),
            default_role: role.map(|role| role.label),
            gained,
        });
    }
    Ok(options)
}
