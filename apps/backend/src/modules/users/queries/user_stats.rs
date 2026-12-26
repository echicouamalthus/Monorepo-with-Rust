use crate::modules::auth::{Role, TwoFactorSecret, User, UserStatus};
use crate::modules::users::contracts::{TabCount, UserStats};
use crate::modules::users::mockup;
use crate::modules::users::models::{Invitation, InvitationStatus, Suspension};

/// Les chiffres d'en-tête et les quatre indicateurs de S20.
pub async fn handle() -> laravel::Result<UserStats> {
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

    let active = User::query()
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
        User::query()
            .filter(User::status.eq(UserStatus::Active) & User::id.is_in(&protected))
            .count()
            .await?
    };

    Ok(UserStats {
        accounts: User::query().count().await?,
        roles: Role::query().count().await?,
        teams: mockup::TEAMS,
        active,
        active_this_month: User::query()
            .filter(User::status.eq(UserStatus::Active) & User::created_at.ge(month))
            .count()
            .await?,
        pending_invitations: pending.len() as u64,
        oldest_invitation_days,
        suspended: User::query()
            .filter(User::status.eq(UserStatus::Suspended))
            .count()
            .await?,
        suspended_auto: Suspension::query()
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
