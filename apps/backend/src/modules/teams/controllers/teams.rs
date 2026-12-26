use laravel::container::Inject;
use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::authz::user_can;
use crate::modules::auth::{Role, User};
use crate::modules::core::audit::{AuditLog, Origin};
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;
use crate::modules::core::routing::encode;
use crate::modules::teams::actions::{create_team, delete_team, update_team};
use crate::modules::teams::contracts::{TeamTabCount, TeamView, TeamsIndexProps, TeamsShowProps};
use crate::modules::teams::models::Team;
use crate::modules::teams::policies::TeamPolicy;
use crate::modules::teams::queries::{activity, teams};
use crate::modules::teams::validators::{DestroyTeam, StoreTeam, TeamsIndexQuery, UpdateTeam};

const INDEX: &str = "/admin/teams";

/// Les chiffres des onglets du module Utilisateurs (« Utilisateurs · 48 », « Équipes · 7 »).
async fn tab_counts(teams: u64) -> laravel::Result<Vec<TeamTabCount>> {
    Ok(vec![
        TeamTabCount {
            route: "/admin/users".to_owned(),
            count: User::query().count().await?,
        },
        TeamTabCount {
            route: INDEX.to_owned(),
            count: teams,
        },
    ])
}

/// La grille et la liste de S30 (statiques : les deux vues de la maquette).
fn views() -> Vec<TeamView> {
    [
        ("grid", "teams.view.grid", "layout-grid"),
        ("list", "teams.view.list", "list"),
    ]
    .into_iter()
    .map(|(value, label, icon)| TeamView {
        value: value.to_owned(),
        label: label.to_owned(),
        icon: icon.to_owned(),
    })
    .collect()
}

/// `GET /admin/teams` (S30) : toutes les équipes ; la vue choisie est gardée par le navigateur.
pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(query): Query<TeamsIndexQuery>,
) -> laravel::Result<Page> {
    me.authorize(TeamPolicy::view, ()).await?;

    let (cards, members) = teams::cards().await?;
    let count = cards.len() as u64;
    Ok(contracts::render(TeamsIndexProps {
        teams: cards,
        members,
        views: views(),
        form: teams::form_options().await?,
        can: teams::abilities(&me).await?,
        created: query.created,
        tab_counts: tab_counts(count).await?,
    }))
}

/// `POST /admin/teams` (M30) : retour à S30, la nouvelle équipe encadrée et le toast E30.
pub async fn store(Authenticated(me): Authenticated<User>, form: ValidRequest<StoreTeam>) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let role = input.default_role_id;
    let (team, members) = create_team::handle(input, &origin).await?;

    let mut redirect = Redirect::to(format!("{INDEX}?created={}", team.id))
        .with("status", message("teams.team.created", &[("name", &team.name)]));
    let role = match role {
        Some(id) if members > 0 => Role::find(id).await?,
        _ => None,
    };
    // E30 : « 2 membres ont reçu le rôle Magasinier. »
    if let Some(role) = role {
        let key = if members == 1 {
            "teams.team.created_detail_one"
        } else {
            "teams.team.created_detail_many"
        };
        redirect = redirect.with(
            "status_detail",
            message(key, &[("count", &members.to_string()), ("role", &role.label)]),
        );
    }
    Ok(redirect)
}

/// `GET /admin/teams/{team}` (S31).
pub async fn show(
    Authenticated(me): Authenticated<User>,
    team: Team,
    log: Inject<dyn AuditLog>,
) -> laravel::Result<Page> {
    me.authorize(TeamPolicy::view, ()).await?;

    let detail = teams::detail(&team).await?;
    let member_ids: Vec<u64> = detail.members.iter().map(|member| member.id).collect();
    let audit_url = user_can(&me, "audit.view")
        .await?
        .then(|| format!("/admin/audit?search={}", encode(&team.name)));
    Ok(contracts::render(TeamsShowProps {
        activity: activity::recent(&*log, team.id, &member_ids).await?,
        team: detail,
        audit_url,
        form: teams::form_options().await?,
        can: teams::abilities(&me).await?,
    }))
}

/// `PUT /admin/teams/{team}` (M31 « Enregistrer »).
pub async fn update(
    Authenticated(me): Authenticated<User>,
    mut team: Team,
    form: ValidRequest<UpdateTeam>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    update_team::handle(&mut team, input, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::to(teams::url(&team)).with("status", message("teams.team.updated", &[("name", &team.name)])))
}

/// `DELETE /admin/teams/{team}` (M34).
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    team: Team,
    form: ValidRequest<DestroyTeam>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let name = team.name.clone();
    delete_team::handle(team, &input.confirmation, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::to(INDEX).with("status", message("teams.team.deleted", &[("name", &name)])))
}
