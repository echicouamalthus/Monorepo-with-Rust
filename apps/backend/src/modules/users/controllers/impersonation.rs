use laravel::auth::Auth;
use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::core::routing::APP_HOME;
use crate::modules::users::IMPERSONATOR_SESSION_KEY;
use crate::modules::users::actions::{start_impersonation, stop_impersonation};
use crate::modules::users::policies::UserPolicy;

const USERS: &str = "/admin/users";

/// `POST /admin/users/{user}/impersonate` (M91)
pub async fn store(
    Authenticated(admin): Authenticated<User>,
    user: User,
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    if session.has(IMPERSONATOR_SESSION_KEY) {
        laravel::abort!(403, "users.impersonation.already_active");
    }
    admin.authorize(UserPolicy::impersonate, &user).await?;

    let origin = Origin::from_request(&request, Some(admin.id));
    let back_to = back_to(&request);
    start_impersonation::handle(&auth, &session, &origin, &admin, &user, &back_to).await?;

    Ok(Redirect::to(APP_HOME).with(
        "status",
        message("users.impersonation.started", &[("name", &user.name)]),
    ))
}

/// `DELETE /impersonation` (M90 « Revenir à mon compte »)
pub async fn destroy(auth: Auth<User>, session: Session, request: Request) -> laravel::Result<Redirect> {
    let origin = Origin::from_request(&request, None);
    let Some(stopped) = stop_impersonation::handle(&auth, &session, origin).await? else {
        laravel::abort!(409, "users.impersonation.none");
    };

    Ok(Redirect::to(stopped.back_to.as_deref().unwrap_or(USERS)).with(
        "status",
        message("users.impersonation.stopped", &[("name", &stopped.admin.name)]),
    ))
}

/// La page admin d'où part la demande (liste filtrée, fiche) ; la liste sinon. Seul un
/// chemin local sous `/admin` est gardé : le retour ne mène jamais hors du site.
fn back_to(request: &Request) -> String {
    request
        .header("referer")
        .and_then(|referer| {
            let path = referer.split_once("://").map_or(referer, |(_, rest)| rest);
            path.find('/').map(|slash| &path[slash..])
        })
        .filter(|path| path.starts_with("/admin") && !path.starts_with("//"))
        .unwrap_or(USERS)
        .to_owned()
}
