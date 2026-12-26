//! S24 · Activité : ce que le compte a fait et ce qu'on a fait sur lui (`audit.view`).

use laravel::inertia::Page;
use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::auth::authz::user_can;
use crate::modules::core::audit::AuditLog;
use crate::modules::core::contracts;
use crate::modules::users::contracts::{UserFile, UsersActivityProps};
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::queries::activity;
use crate::modules::users::queries::user_file::{self, Tab};

#[laravel::query]
#[derive(specta::Type)]
pub struct ActivityFilters {
    #[validate(max_length(20).message("core.validation.max_length?max=:max"))]
    pub filter: Option<String>,
}

/// `GET /admin/users/{user}/activity?filter=…`
pub async fn index(
    Authenticated(me): Authenticated<User>,
    user: User,
    session: Session,
    log: Inject<dyn AuditLog>,
    Query(filters): Query<ActivityFilters>,
) -> laravel::Result<Page> {
    me.authorize(UserPolicy::view, &user).await?;
    laravel::abort_unless(user_can(&me, "audit.view").await?, 403)?;

    let file = user_file::build(&me, &user, Tab::Activity, Some(&session.id())).await?;
    Ok(contracts::render(activity_props(&*log, &user, file, &filters).await?))
}

/// L'onglet Activité d'une fiche, vue d'administration ou Mon profil (S60).
pub async fn activity_props(
    log: &dyn AuditLog,
    user: &User,
    file: UserFile,
    filters: &ActivityFilters,
) -> laravel::Result<UsersActivityProps> {
    let filter = activity::known_filter(filters.filter.as_deref());
    let (entries, total) = activity::entries(log, user, filter).await?;
    Ok(UsersActivityProps {
        file,
        filter: filter.to_owned(),
        filter_options: activity::filter_options(),
        entries,
        total,
    })
}
