//! S27 : les invitations (onglet « Invitations » de Utilisateurs), et « Révoquer ».

use laravel::inertia::Page;
use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::revoke_invitation;
use crate::modules::users::contracts::UsersInvitationsProps;
use crate::modules::users::controllers::users::role_options;
use crate::modules::users::mockup;
use crate::modules::users::models::{INVITATION_TTL_DAYS, Invitation};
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

    Ok(contracts::render(UsersInvitationsProps {
        invitations: list_invitations::rows(&page).await?,
        search: filters.search,
        status: status.to_owned(),
        status_options: list_invitations::filter_options(),
        counts: list_invitations::counts().await?,
        tab_counts: user_stats::tab_counts(&user_stats::handle().await?),
        ttl_days: INVITATION_TTL_DAYS,
        phone_prefix: mockup::PHONE_PREFIX.to_owned(),
        teams: mockup::TEAM_LIST.iter().map(|(name, _)| (*name).to_owned()).collect(),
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
