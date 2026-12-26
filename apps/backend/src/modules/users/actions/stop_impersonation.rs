use laravel::auth::Auth;
use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::users::{IMPERSONATION_RETURN_KEY, IMPERSONATION_STARTED_KEY, IMPERSONATOR_SESSION_KEY};

/// Ce que rend la fin d'une impersonation : l'admin reconnecté et la page où le ramener.
pub struct Stopped {
    pub admin: User,
    pub back_to: Option<String>,
}

/// Reconnecte l'admin d'origine et inscrit la fin au journal, à son nom.
/// Renvoie `None` si la session n'est pas impersonnée.
pub async fn handle(auth: &Auth<User>, session: &Session, origin: Origin) -> laravel::Result<Option<Stopped>> {
    let Some(admin_id) = session.get::<u64>(IMPERSONATOR_SESSION_KEY) else {
        return Ok(None);
    };
    let admin = User::find_or_fail(admin_id).await?;
    let impersonated = auth.id().await?;
    let back_to = session.get::<String>(IMPERSONATION_RETURN_KEY);

    auth.login(&admin).await?;
    session.forget(IMPERSONATOR_SESSION_KEY);
    session.forget(IMPERSONATION_STARTED_KEY);
    session.forget(IMPERSONATION_RETURN_KEY);

    let entry = Origin {
        actor_id: Some(admin.id),
        ..origin
    }
    .entry("user.impersonation_stopped");
    match impersonated {
        Some(id) => entry.target("user", id).record().await?,
        None => entry.record().await?,
    }

    Ok(Some(Stopped { admin, back_to }))
}
