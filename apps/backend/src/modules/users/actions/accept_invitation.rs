use laravel::db;
use laravel::model::update;
use laravel::validation::invalid;

use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::users::models::{Invitation, InvitationStatus};
use crate::modules::users::validators::AcceptInvitation;

/// S05 (FR-005) : `invited` → `active`, l'invitation → `accepted`. Renvoie le compte, que le
/// contrôleur connecte.
pub async fn handle(invitation: &mut Invitation, input: AcceptInvitation, origin: &Origin) -> laravel::Result<User> {
    if !invitation.is_open() {
        invalid!(password => "users.invitation.closed");
    }
    let Some(mut user) = User::find(invitation.user_id).await? else {
        invalid!(password => "users.invitation.closed");
    };
    if user.status != UserStatus::Invited {
        invalid!(password => "users.invitation.closed");
    }

    db::transaction(async |_| {
        update!(user {
            name: User::full_name(&input.first_name, &input.last_name),
            first_name: input.first_name.trim(),
            last_name: input.last_name.trim(),
            password: &input.password,
            status: UserStatus::Active,
            must_change_password: false,
            email_verified_at: laravel::now(),
        })
        .await?;
        update!(invitation {
            status: InvitationStatus::Accepted,
            accepted_at: laravel::now(),
        })
        .await?;
        origin
            .entry("invitation.accepted")
            .target("user", user.id)
            .record()
            .await?;
        Ok(user)
    })
    .await
}
