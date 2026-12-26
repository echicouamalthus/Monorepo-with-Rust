use crate::modules::core::audit::Origin;
use crate::modules::users::models::{Invitation, InvitationStatus};

/// `ExpireInvitations` (RG-15) : une invitation en attente dont la date est passée devient
/// `expired` (`invitation.expired`, acteur système). Renvoie le nombre d'invitations.
pub async fn handle() -> laravel::Result<u64> {
    let due = Invitation::query()
        .filter(
            Invitation::status.eq(InvitationStatus::Pending) & Invitation::expires_at.le(laravel::now().timestamp()),
        )
        .get()
        .await?;
    let mut expired = 0;
    for invitation in due {
        Invitation::query()
            .filter(Invitation::id.eq(invitation.id) & Invitation::status.eq(InvitationStatus::Pending))
            .update()
            .status(InvitationStatus::Expired)
            .await?;
        Origin::system()
            .entry("invitation.expired")
            .target("user", invitation.user_id)
            .record()
            .await?;
        expired += 1;
    }
    Ok(expired)
}
