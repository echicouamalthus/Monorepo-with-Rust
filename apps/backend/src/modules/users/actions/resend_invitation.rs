use laravel::db;
use laravel::model::update;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::users::invitations;
use crate::modules::users::models::{Invitation, InvitationStatus};

/// S27 « Renvoyer » : l'ancienne invitation est révoquée, une nouvelle part avec 7 jours de
/// validité ; l'ancien lien cesse de fonctionner (05 §7).
pub async fn handle(actor: &User, invitation: &mut Invitation, origin: &Origin) -> laravel::Result<Invitation> {
    if !matches!(invitation.status, InvitationStatus::Pending | InvitationStatus::Expired) {
        invalid!(invitation => "users.invitation.closed");
    }
    let Some(user) = User::find(invitation.user_id).await? else {
        invalid!(invitation => "users.invitation.closed");
    };
    if user.status != UserStatus::Invited {
        invalid!(invitation => "users.invitation.closed");
    }
    // Une invitation plus récente du même compte l'a déjà remplacée.
    if invitation.status == InvitationStatus::Expired && Invitation::pending_for(user.id).await?.is_some() {
        invalid!(invitation => "users.invitation.replaced");
    }

    db::transaction(async |_| {
        if invitation.status == InvitationStatus::Pending {
            update!(invitation {
                status: InvitationStatus::Revoked,
                revoked_at: laravel::now(),
            })
            .await?;
        }
        let renewed = invitations::issue(&user, actor).await?;
        origin
            .entry("invitation.resent")
            .target("user", user.id)
            .after(json!({ "email": user.email }))
            .record()
            .await?;
        Ok(renewed)
    })
    .await
}
