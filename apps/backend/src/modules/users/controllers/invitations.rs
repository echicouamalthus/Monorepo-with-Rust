//! S27 : les invitations (onglet « Invitations » de Utilisateurs), et « Révoquer ».

use laravel::inertia::Page;
use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::auth::authz::{team_reach, user_reach};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::Capability;
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;
use crate::modules::core::settings;
use crate::modules::teams::TeamsCapability;
use crate::modules::users::UsersCapability;
use crate::modules::users::actions::revoke_invitation;
use crate::modules::users::contracts::UsersInvitationsProps;
use crate::modules::users::controllers::users::{role_options, team_filter_options};
use crate::modules::users::models::Invitation;
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::queries::{list_invitations, user_stats};
use crate::modules::users::validators::InvitationFilters;

/// `GET /admin/users/invitations`
pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(filters): Query<InvitationFilters>,
) -> laravel::Result<Page> {
    me.authorize(UserPolicy::invite, ()).await?;

    let status = list_invitations::known_filter(filters.status.as_deref());
    let page = list_invitations::handle(filters.search.as_deref(), status).await?;

    let org = settings::current().await?;
    Ok(contracts::render(UsersInvitationsProps {
        invitations: list_invitations::rows(&page).await?,
        search: filters.search,
        status: status.to_owned(),
        status_options: list_invitations::filter_options(),
        counts: list_invitations::counts().await?,
        tab_counts: user_stats::tab_counts(
            &user_stats::handle(
                &user_reach(&me, UsersCapability::View.name()).await?,
                &team_reach(&me, TeamsCapability::View.name()).await?,
            )
            .await?,
        ),
        ttl_days: org.invitation_ttl_days,
        phone_prefix: org.phone_prefix.clone(),
        teams: team_filter_options().await?,
        roles: role_options().await?,
    }))
}

/// `DELETE /admin/users/invitations/{invitation}` : après la confirmation « Révoquer une invitation ».
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    mut invitation: Invitation,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(UserPolicy::invite, ()).await?;
    revoke_invitation::handle(&mut invitation, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with(
        "status",
        message("users.invitation.revoked", &[("email", invitation.email.as_str())]),
    ))
}
