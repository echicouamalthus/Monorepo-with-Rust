use laravel::db::Builder;

use crate::modules::auth::{Role, TwoFactorSecret, User, UserStatus};
use crate::modules::core::authz::Reach;
use crate::modules::teams::queries::memberships;
use crate::modules::users::contracts::{TabCount, UserStats};
use crate::modules::users::models::{Invitation, InvitationStatus, Suspension};

/// Les comptes que le lecteur voit (sa portée de `users.view`, D-123).
fn visible(reach: &Reach) -> Builder<User> {
    match reach.ids() {
        Some(ids) => User::query().filter(User::id.is_in(ids)),
        None => User::query(),
    }
}

/// Les chiffres d'en-tête et les quatre indicateurs de S20, dans la portée `reach` (comptes) et
/// `teams` (portée de `teams.view`) ; les
/// invitations (droit sans portée) restent toutes comptées.
pub async fn handle(reach: &Reach, teams: &Reach) -> laravel::Result<UserStats> {
    let now = laravel::now();
    let month = now.first_of_month()?.start_of_day()?;
    let pending = Invitation::query()
        .filter(Invitation::status.eq(InvitationStatus::Pending) & Invitation::expires_at.gt(now.timestamp()))
        .order_by(Invitation::created_at.asc())
        .get()
        .await?;
    let oldest_invitation_days = pending.first().map(|invitation| {
        let seconds = now.timestamp().as_second() - invitation.created_at.as_second();
        u64::try_from(seconds / 86_400).unwrap_or(0)
    });

    let active = visible(reach)
        .filter(User::status.eq(UserStatus::Active))
        .count()
        .await?;
    let protected: Vec<u64> = TwoFactorSecret::query()
        .filter(TwoFactorSecret::confirmed_at.is_not_null())
        .get()
        .await?
        .into_iter()
        .map(|secret| secret.user_id)
        .collect();
    let active_protected = if protected.is_empty() {
        0
    } else {
        visible(reach)
            .filter(User::status.eq(UserStatus::Active) & User::id.is_in(&protected))
            .count()
            .await?
    };

    Ok(UserStats {
        accounts: visible(reach).count().await?,
        roles: Role::query().count().await?,
        teams: memberships::count(teams).await?,
        active,
        active_this_month: visible(reach)
            .filter(User::status.eq(UserStatus::Active) & User::created_at.ge(month))
            .count()
            .await?,
        pending_invitations: pending.len() as u64,
        oldest_invitation_days,
        suspended: visible(reach)
            .filter(User::status.eq(UserStatus::Suspended))
            .count()
            .await?,
        suspended_auto: match reach.ids() {
            Some(ids) => Suspension::query().filter(Suspension::user_id.is_in(ids)),
            None => Suspension::query(),
        }
        .filter(Suspension::lifted_at.is_null() & Suspension::ends_at.is_not_null())
        .count()
        .await?,
        without_mfa: active - active_protected,
    })
}

/// « Utilisateurs · 48 », « Équipes · 7 », « Invitations · 4 ».
pub fn tab_counts(stats: &UserStats) -> Vec<TabCount> {
    [
        ("/admin/users", stats.accounts),
        ("/admin/users/teams", stats.teams),
        ("/admin/users/invitations", stats.pending_invitations),
    ]
    .into_iter()
    .map(|(route, count)| TabCount {
        route: route.to_owned(),
        count,
    })
    .collect()
}
