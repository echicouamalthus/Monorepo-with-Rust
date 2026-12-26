use laravel::model::update;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::core::audit::Origin;
use crate::modules::users::models::{Invitation, InvitationStatus};

/// S27 « Révoquer » (après confirmation) : le lien cesse de fonctionner. Le compte reste
/// `invited` (D-052) ; un nouvel envoi lui en créera une autre.
pub async fn handle(invitation: &mut Invitation, origin: &Origin) -> laravel::Result<()> {
    if !matches!(invitation.status, InvitationStatus::Pending | InvitationStatus::Expired) {
        invalid!(invitation => "users.invitation.closed");
    }
    update!(invitation {
        status: InvitationStatus::Revoked,
        revoked_at: laravel::now(),
    })
    .await?;
    origin
        .entry("invitation.revoked")
        .target("user", invitation.user_id)
        .after(json!({ "email": invitation.email }))
        .record()
        .await
}
