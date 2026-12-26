use laravel::container::Inject;
use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::CapabilityCatalog;
use crate::modules::core::contracts::{self, PageOf};
use crate::modules::core::i18n::message;
use crate::modules::rbac::actions::access_requests;
use crate::modules::rbac::contracts::AccessRequestsIndexProps;
use crate::modules::rbac::policies::RolePolicy;
use crate::modules::rbac::queries::access_requests as list;
use crate::modules::rbac::validators::{AccessRequestFilters, StoreAccessRequest};

/// La clé de flash qui porte la référence de la demande envoyée (état E06 de l'écran 403).
pub const SENT_FLASH: &str = "access_request";

/// `GET /admin/roles/access-requests` (S43) : « À traiter » ou « Traitées ».
pub async fn index(
    Authenticated(me): Authenticated<User>,
    catalog: Inject<CapabilityCatalog>,
    Query(filters): Query<AccessRequestFilters>,
) -> laravel::Result<Page> {
    if !RolePolicy::manage(&me).await? {
        laravel::abort!(403, "rbac.role.cannot_manage");
    }
    let tab = match filters.tab.as_deref() {
        Some("handled") => "handled",
        _ => "pending",
    };
    let resource = filters.resource.filter(|resource| !resource.is_empty());
    let page = list::page(tab, filters.search.as_deref(), resource.as_deref(), &catalog).await?;
    let rows = list::rows(page.items(), &catalog).await?;
    let (pending_count, handled_count) = list::counts().await?;
    Ok(contracts::render(AccessRequestsIndexProps {
        tab: tab.to_owned(),
        requests: PageOf::with_data(&page, rows),
        pending_count,
        handled_count,
        search: filters.search,
        resource,
        resources: list::resource_options(&catalog).await?,
        can_grant: RolePolicy::grant_access(&me).await?,
    }))
}

/// `POST /access-requests` (M06) : depuis l'écran 403 ; on y revient avec la référence de la
/// demande (E06). 5 envois par minute et par compte au plus (D-121, comme D-059).
pub async fn store(
    Authenticated(me): Authenticated<User>,
    catalog: Inject<CapabilityCatalog>,
    form: ValidRequest<StoreAccessRequest>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    if rate_limit::attempt(&format!("access-request:{}", me.id), Limit::per_minute(5))
        .await?
        .is_err()
    {
        invalid!(capability => "rbac.access.throttled");
    }
    let origin = Origin::from_request(&request, Some(me.id));
    let sent = access_requests::send(&me, input, &catalog, &origin).await?;
    let reference = access_requests::reference(&sent);
    Ok(Redirect::back()
        .with("status", message("rbac.access.sent", &[("reference", &reference)]))
        .with(SENT_FLASH, reference))
}
