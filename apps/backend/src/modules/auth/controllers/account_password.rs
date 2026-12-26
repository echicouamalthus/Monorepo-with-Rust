//! M63 « Changer le mot de passe », depuis Mon profil.

use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::modules::auth::validators::UpdateOwnPassword;
use crate::modules::auth::{SessionRecord, User};
use crate::modules::core::audit::Origin;

/// `PUT /account/password` : les autres sessions se ferment, celle-ci reste ouverte.
pub async fn update(
    auth: Auth<User>,
    Authenticated(me): Authenticated<User>,
    session: Session,
    form: ValidRequest<UpdateOwnPassword>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    auth.update_password(&input.password).await?;
    // `update_password` invalide déjà les autres sessions ; leurs lignes quittent aussi la liste.
    SessionRecord::query()
        .filter(SessionRecord::user_id.eq(me.id) & SessionRecord::id.ne(session.id()))
        .delete()
        .await?;
    Origin::from_request(&request, Some(me.id))
        .entry("user.password_changed")
        .target("user", me.id)
        .after(json!({ "method": "account" }))
        .record()
        .await?;
    Ok(Redirect::back().with("status", "auth.password.updated"))
}
