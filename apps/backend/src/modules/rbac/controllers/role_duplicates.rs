use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::rbac::actions::duplicate_role;
use crate::modules::rbac::validators::DuplicateRole;

/// `POST /admin/roles/{role}/duplicates` (M41) : on arrive dans l'éditeur de la copie.
pub async fn store(
    Authenticated(me): Authenticated<User>,
    role: Role,
    form: ValidRequest<DuplicateRole>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let copy = duplicate_role::handle(&role, input, &origin).await?;

    Ok(Redirect::to(format!("/admin/roles/{}/edit", copy.id)).with(
        "status",
        message(
            "rbac.role.duplicated",
            &[("name", &copy.label), ("source", &role.label)],
        ),
    ))
}
