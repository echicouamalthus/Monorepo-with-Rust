//! Émettre un lien d'invitation : la ligne `invitations` et l'e-mail mis en file (S25, et
//! « Renvoyer » de S27). Le jeton en clair ne vit que dans l'e-mail, chiffré dans la file.

use laravel::model::create;
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::modules::auth::User;
use crate::modules::auth::mail::deliver;
use crate::modules::core::settings;
use crate::modules::users::mail as notices;
use crate::modules::users::models::{Invitation, InvitationStatus};

pub async fn issue(user: &User, inviter: &User) -> laravel::Result<Invitation> {
    let (token, token_hash) = Invitation::new_token();
    let expires_at = laravel::now()
        .plus(settings::current().await?.invitation_ttl_days.days())
        .timestamp();
    let invitation = create!(Invitation {
        user_id: user.id,
        email: &user.email,
        token_hash,
        status: InvitationStatus::Pending,
        invited_by: Some(inviter.id),
        expires_at,
        accepted_at: None::<Timestamp>,
        revoked_at: None::<Timestamp>,
    })
    .await?;
    let roles: Vec<String> = user.roles().get().await?.into_iter().map(|role| role.label).collect();
    let url = laravel::url::to(&format!("/invitations/{token}"));
    deliver(user, notices::invitation(user, &inviter.name, &roles, url, expires_at)).await?;
    Ok(invitation)
}
