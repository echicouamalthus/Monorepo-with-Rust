use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::rbac::actions::access_requests;
use crate::modules::rbac::models::AccessRequest;
use crate::modules::rbac::validators::{GrantAccessRequest, RefuseAccessRequest};

async fn requester_name(request: &AccessRequest) -> laravel::Result<String> {
    Ok(User::find(request.user_id)
        .await?
        .map(|user| user.name)
        .unwrap_or_default())
}

/// `POST /admin/roles/access-requests/{access_request}/grants` (M45 « Accorder le rôle »).
pub async fn grant(
    Authenticated(me): Authenticated<User>,
    mut access_request: AccessRequest,
    form: ValidRequest<GrantAccessRequest>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let role = access_requests::grant(&me, &mut access_request, input.role_id, input.message, &origin).await?;
    let name = requester_name(&access_request).await?;
    Ok(Redirect::back().with(
        "status",
        message(
            "rbac.access.granted",
            &[("name", name.as_str()), ("role", role.label.as_str())],
        ),
    ))
}

/// `POST /admin/roles/access-requests/{access_request}/refusals` (M45 « Refuser »).
pub async fn refuse(
    Authenticated(me): Authenticated<User>,
    mut access_request: AccessRequest,
    form: ValidRequest<RefuseAccessRequest>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    access_requests::refuse(&me, &mut access_request, input.message, &origin).await?;
    let name = requester_name(&access_request).await?;
    Ok(Redirect::back().with("status", message("rbac.access.refused", &[("name", name.as_str())])))
}
