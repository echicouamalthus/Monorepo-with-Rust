use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::access::revoke_access;
use crate::modules::auth::{SessionRecord, User};
use crate::modules::core::audit::Origin;

/// M26 : ferme toutes les sessions et révoque les jetons du compte (`user.sessions_revoked`).
pub async fn all(target: &mut User, origin: &Origin) -> laravel::Result<u64> {
    let closed = revoke_access(target).await?;
    origin
        .entry("user.sessions_revoked")
        .target("user", target.id)
        .after(json!({ "closed": closed }))
        .record()
        .await?;
    Ok(closed)
}

/// Fermer une seule session, sans confirmation (`auth.session_revoked`).
pub async fn one(target: &User, session: SessionRecord, origin: &Origin) -> laravel::Result<()> {
    if session.user_id != Some(target.id) {
        invalid!(user => "users.sessions.not_found");
    }
    session.delete().await?;
    origin
        .entry("auth.session_revoked")
        .target("user", target.id)
        .record()
        .await
}
