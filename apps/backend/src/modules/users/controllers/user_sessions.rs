//! S23 · Sessions : appareils connectés et historique des connexions.

use laravel::inertia::Page;
use laravel::prelude::*;

use crate::modules::auth::{SessionRecord, User};
use crate::modules::core::audit::{AuditLog, Origin};
use crate::modules::core::contracts;
use crate::modules::users::actions::sign_out_user;
use crate::modules::users::contracts::UsersSessionsProps;
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::queries::activity;
use crate::modules::users::queries::user_file::{self, Tab};

/// `GET /admin/users/{user}/sessions`
pub async fn index(
    Authenticated(me): Authenticated<User>,
    user: User,
    session: Session,
    log: Inject<dyn AuditLog>,
) -> laravel::Result<Page> {
    me.authorize(UserPolicy::view, &user).await?;

    let file = user_file::build(&me, &user, Tab::Sessions, Some(&session.id())).await?;
    Ok(contracts::render(UsersSessionsProps {
        file,
        history: activity::login_history(&*log, &user).await?,
    }))
}

/// `DELETE /admin/users/{user}/sessions/{session_record}` : fermer une session, sans fenêtre.
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    user: User,
    session_record: SessionRecord,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(UserPolicy::update, &user).await?;
    sign_out_user::one(&user, session_record, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with("status", "users.sessions.closed"))
}
