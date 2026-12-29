//! S60 « Mon profil » (D-087) : la fiche utilisateur appliquée à soi-même, sous `/account`.
//! Aucun droit n'est demandé : chacun voit et modifie son propre compte.

use laravel::auth::RememberToken;
use laravel::inertia::Page;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::modules::auth::{SessionRecord, User};
use crate::modules::core::audit::{AuditLog, Origin};
use crate::modules::core::authz::CapabilityCatalog;
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::{sign_out_user, update_avatar, update_profile};
use crate::modules::users::contracts::UsersSessionsProps;
use crate::modules::users::controllers::user_activity::{ActivityFilters, activity_props};
use crate::modules::users::controllers::{user_roles, user_teams, users};
use crate::modules::users::models::UserProfile;
use crate::modules::users::queries::activity;
use crate::modules::users::queries::user_file::{self, Tab};
use crate::modules::users::validators::{UpdateOwnAvatar, UpdateOwnProfile, UpdateProfile};

/// `GET /account` : Profil.
pub async fn show(Authenticated(me): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let file = user_file::build_own(&me, Tab::Profile, Some(&session.id())).await?;
    Ok(contracts::render(users::profile_props(&me, file).await?))
}

/// `GET /account/roles` : Mes permissions, en lecture seule.
pub async fn roles(
    Authenticated(me): Authenticated<User>,
    session: Session,
    catalog: Inject<CapabilityCatalog>,
) -> laravel::Result<Page> {
    let file = user_file::build_own(&me, Tab::Roles, Some(&session.id())).await?;
    Ok(contracts::render(user_roles::roles_props(&me, file, &catalog).await?))
}

/// `GET /account/teams`
pub async fn teams(
    Authenticated(me): Authenticated<User>,
    session: Session,
    catalog: Inject<CapabilityCatalog>,
) -> laravel::Result<Page> {
    let file = user_file::build_own(&me, Tab::Teams, Some(&session.id())).await?;
    Ok(contracts::render(
        user_teams::teams_props(&me, &me, file, &catalog).await?,
    ))
}

/// `GET /account/sessions`
pub async fn sessions(
    Authenticated(me): Authenticated<User>,
    session: Session,
    log: Inject<dyn AuditLog>,
) -> laravel::Result<Page> {
    let file = user_file::build_own(&me, Tab::Sessions, Some(&session.id())).await?;
    Ok(contracts::render(UsersSessionsProps {
        file,
        history: activity::login_history(&*log, &me).await?,
    }))
}

/// `GET /account/activity?filter=…` : sa propre activité, sans `audit.view`.
pub async fn activity(
    Authenticated(me): Authenticated<User>,
    session: Session,
    log: Inject<dyn AuditLog>,
    Query(filters): Query<ActivityFilters>,
) -> laravel::Result<Page> {
    let file = user_file::build_own(&me, Tab::Activity, Some(&session.id())).await?;
    Ok(contracts::render(activity_props(&*log, &me, file, &filters).await?))
}

/// `PUT /account` : prénom, nom, téléphone, langue et fuseau ; le reste ne bouge pas.
pub async fn update(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<UpdateOwnProfile>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let profile = UserProfile::of(me.id).await?;
    let full = UpdateProfile {
        first_name: input.first_name,
        last_name: input.last_name,
        email: me.email.clone(),
        phone: input.phone,
        locale: input.locale,
        timezone: input.timezone,
        job_title_id: profile.as_ref().and_then(|profile| profile.job_title_id),
        site_id: profile.as_ref().and_then(|profile| profile.site_id),
        manager_id: profile.as_ref().and_then(|profile| profile.manager_id),
    };
    let origin = Origin::from_request(&request, Some(me.id));
    let mut me = me;
    update_profile::handle(&mut me, full, &origin).await?;

    Ok(Redirect::back().with("status", "users.account_page.saved"))
}

/// `POST /account/avatar`
pub async fn store_avatar(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<UpdateOwnAvatar>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let mut me = me;
    update_avatar::store(&mut me, input.photo, &origin).await?;
    Ok(Redirect::back().with("status", "users.account_page.avatar_saved"))
}

/// `DELETE /account/avatar`
pub async fn destroy_avatar(Authenticated(me): Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    let origin = Origin::from_request(&request, Some(me.id));
    let mut me = me;
    update_avatar::remove(&mut me, &origin).await?;
    Ok(Redirect::back().with("status", "users.account_page.avatar_removed"))
}

/// `POST /account/sign-outs` : « Déconnecter toutes les sessions » ferme les autres ; celle-ci
/// reste ouverte.
pub async fn sign_out_others(
    Authenticated(me): Authenticated<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let closed = SessionRecord::query()
        .filter(SessionRecord::user_id.eq(me.id) & SessionRecord::id.ne(session.id()))
        .delete()
        .await?;
    // Les « rester connecté » des autres appareils cessent aussi de valoir.
    let mut me = me;
    update!(me {
        remember_token: None::<RememberToken>
    })
    .await?;
    Origin::from_request(&request, Some(me.id))
        .entry("user.sessions_revoked")
        .target("user", me.id)
        .after(json!({ "closed": closed, "kept_current": true }))
        .record()
        .await?;
    Ok(Redirect::back().with(
        "status",
        message("users.sessions.all_closed", &[("count", closed.to_string())]),
    ))
}

/// `DELETE /account/sessions/{session_record}` : fermer une de ses sessions.
pub async fn destroy_session(
    Authenticated(me): Authenticated<User>,
    session_record: SessionRecord,
    request: Request,
) -> laravel::Result<Redirect> {
    sign_out_user::one(&me, session_record, &Origin::from_request(&request, Some(me.id))).await?;
    Ok(Redirect::back().with("status", "users.sessions.closed"))
}
