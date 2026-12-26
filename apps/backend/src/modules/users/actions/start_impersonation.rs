use laravel::auth::Auth;
use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::users::{IMPERSONATION_RETURN_KEY, IMPERSONATION_STARTED_KEY, IMPERSONATOR_SESSION_KEY};

/// L'admin devient `target` dans cette session ; son id, l'heure et la page de départ sont
/// gardés pour le bandeau M90 et le retour. Le début est inscrit au journal (D-044).
pub async fn handle(
    auth: &Auth<User>,
    session: &Session,
    origin: &Origin,
    admin: &User,
    target: &User,
    back_to: &str,
) -> laravel::Result<()> {
    auth.login(target).await?;
    session.put(IMPERSONATOR_SESSION_KEY, admin.id);
    session.put(IMPERSONATION_STARTED_KEY, laravel::now().timestamp().to_string());
    session.put(IMPERSONATION_RETURN_KEY, back_to.to_owned());

    origin
        .entry("user.impersonation_started")
        .target("user", target.id)
        .record()
        .await
}
