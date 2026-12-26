//! S27 : les invitations, les plus récentes d'abord, avec leur statut tenant compte de la date.

use std::collections::HashMap;

use laravel::pagination::Paginator;

use crate::modules::auth::{User, UserStatus};
use crate::modules::core::contracts::PageOf;
use crate::modules::users::contracts::{FilterOption, InvitationCounts, InvitationRow, RoleBadge};
use crate::modules::users::models::{Invitation, InvitationStatus};

pub const PER_PAGE: u64 = 15;

/// Les filtres de S27, le premier par défaut : `open` = en attente et expirées.
pub const FILTERS: [(&str, &str); 6] = [
    ("open", "users.invitation.filter_open"),
    ("pending", "users.invitation_status.pending"),
    ("expired", "users.invitation_status.expired"),
    ("accepted", "users.invitation_status.accepted"),
    ("revoked", "users.invitation_status.revoked"),
    ("all", "users.invitation.filter_all"),
];

pub fn filter_options() -> Vec<FilterOption> {
    FILTERS
        .iter()
        .map(|(value, label)| FilterOption {
            value: (*value).to_owned(),
            label: (*label).to_owned(),
        })
        .collect()
}

pub fn known_filter(status: Option<&str>) -> &'static str {
    FILTERS
        .iter()
        .find(|(value, _)| Some(*value) == status)
        .map_or("open", |(value, _)| value)
}

/// Le statut affiché : une invitation en attente dont la date est passée est expirée.
pub fn effective(invitation: &Invitation) -> InvitationStatus {
    if invitation.status == InvitationStatus::Pending && !invitation.is_open() {
        InvitationStatus::Expired
    } else {
        invitation.status
    }
}

pub async fn handle(search: Option<&str>, status: &str) -> laravel::Result<Paginator<Invitation>> {
    let now = laravel::now().timestamp();
    let mut query = Invitation::query()
        .order_by(Invitation::created_at.desc())
        .order_by(Invitation::id.desc());
    if let Some(search) = search.map(str::trim).filter(|search| !search.is_empty()) {
        query = query.filter(Invitation::email.contains(search.to_lowercase()));
    }
    let pending = Invitation::status.eq(InvitationStatus::Pending);
    query = match status {
        "open" => query.filter(pending | Invitation::status.eq(InvitationStatus::Expired)),
        "pending" => query.filter(pending & Invitation::expires_at.gt(now)),
        "expired" => {
            query.filter(Invitation::status.eq(InvitationStatus::Expired) | (pending & Invitation::expires_at.le(now)))
        }
        "accepted" => query.filter(Invitation::status.eq(InvitationStatus::Accepted)),
        "revoked" => query.filter(Invitation::status.eq(InvitationStatus::Revoked)),
        _ => query,
    };
    Ok(query.paginate(PER_PAGE).await?.with_query_string())
}

/// Les lignes de la page : comptes invités (et leurs rôles), auteurs, invitations remplacées.
pub async fn rows(page: &Paginator<Invitation>) -> laravel::Result<PageOf<InvitationRow>> {
    let mut user_ids: Vec<u64> = page.items().iter().map(|invitation| invitation.user_id).collect();
    user_ids.extend(page.items().iter().filter_map(|invitation| invitation.invited_by));
    user_ids.sort_unstable();
    user_ids.dedup();
    let users: HashMap<u64, User> = if user_ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .with(User::roles)
            .filter(User::id.is_in(&user_ids))
            .get()
            .await?
            .into_iter()
            .map(|user| (user.id, user))
            .collect()
    };
    // L'invitation en attente de chaque compte : une plus ancienne est remplacée.
    let pending_of: HashMap<u64, u64> = if user_ids.is_empty() {
        HashMap::new()
    } else {
        Invitation::query()
            .filter(Invitation::user_id.is_in(&user_ids) & Invitation::status.eq(InvitationStatus::Pending))
            .get()
            .await?
            .into_iter()
            .map(|invitation| (invitation.user_id, invitation.id))
            .collect()
    };

    Ok(PageOf::new(page, |invitation| {
        let user = users.get(&invitation.user_id);
        let status = effective(invitation);
        let open = matches!(invitation.status, InvitationStatus::Pending | InvitationStatus::Expired);
        // Une invitation expirée qu'une plus récente remplace ne se renvoie plus.
        let superseded = pending_of
            .get(&invitation.user_id)
            .is_some_and(|pending| *pending != invitation.id);
        InvitationRow {
            id: invitation.id,
            user_id: invitation.user_id,
            email: invitation.email.clone(),
            invited_by: invitation
                .invited_by
                .and_then(|id| users.get(&id))
                .map(|author| author.name.clone()),
            roles: user
                .map(|user| {
                    user.roles
                        .iter()
                        .map(|role| RoleBadge {
                            id: role.id,
                            label: role.label.clone(),
                            is_super: role.is_super,
                            is_system: role.is_system,
                        })
                        .collect()
                })
                .unwrap_or_default(),
            sent_at: invitation.created_at,
            expires_at: invitation.expires_at,
            status,
            can_resend: open && !superseded && user.is_some_and(|user| user.status == UserStatus::Invited),
            can_revoke: open,
        }
    }))
}

/// « 4 en attente · 1 expirée » (sous-titre de S27).
pub async fn counts() -> laravel::Result<InvitationCounts> {
    let now = laravel::now().timestamp();
    let pending = Invitation::status.eq(InvitationStatus::Pending);
    Ok(InvitationCounts {
        pending: Invitation::query()
            .filter(pending & Invitation::expires_at.gt(now))
            .count()
            .await?,
        expired: Invitation::query()
            .filter(
                Invitation::status.eq(InvitationStatus::Expired)
                    | (Invitation::status.eq(InvitationStatus::Pending) & Invitation::expires_at.le(now)),
            )
            .count()
            .await?,
    })
}
