//! Les demandes d'accès (D-045, D-120) : envoyées depuis l'écran 403 (M06), accordées en
//! attribuant un rôle ou refusées (M45). Aucune notification avant T7-02 : le message de M45
//! est gardé avec la demande.

use laravel::model::{create, update};
use laravel::prelude::OrAbort;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::{Role, RoleCapability, User};
use crate::modules::core::audit::Origin;
use crate::modules::core::authz::CapabilityCatalog;
use crate::modules::rbac::models::AccessRequest;
use crate::modules::rbac::validators::StoreAccessRequest;
use crate::modules::users::actions::assign_role;

/// « REQ-2026-1218-04 » : la référence montrée au demandeur.
pub fn reference(request: &AccessRequest) -> String {
    use laravel::time::Dates;
    format!("REQ-{}-{:02}", request.created_at.format("%Y-%m%d"), request.id % 100)
}

fn clean(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}

/// M06 : une demande par droit à la fois ; la même demande encore en attente est renvoyée telle
/// quelle au lieu d'être dupliquée.
pub async fn send(
    me: &User,
    input: StoreAccessRequest,
    catalog: &CapabilityCatalog,
    origin: &Origin,
) -> laravel::Result<AccessRequest> {
    if !catalog.specs().iter().any(|spec| spec.name == input.capability) {
        invalid!(capability => "rbac.access.unknown_capability");
    }
    if let Some(pending) = AccessRequest::first_where(
        AccessRequest::user_id.eq(me.id)
            & AccessRequest::capability.eq(input.capability.as_str())
            & AccessRequest::status.eq("sent"),
    )
    .await?
    {
        return Ok(pending);
    }
    let message = clean(input.message);
    let request = create!(AccessRequest {
        user_id: me.id,
        capability: Some(input.capability.as_str()),
        path: input.path.as_str(),
        screen: clean(input.screen),
        message: message.clone(),
        status: "sent",
    })
    .await?;
    origin
        .entry("access_request.sent")
        .target("user", me.id)
        .after(json!({ "capability": input.capability, "path": input.path, "message": message }))
        .record()
        .await?;
    Ok(request)
}

/// Les rôles que M45 peut attribuer pour `capability` : ceux qui le contiennent, hors rôles
/// super (l'Administrateur ne se donne pas depuis une demande), le plus restreint d'abord.
pub async fn grantable_roles(capability: &str) -> laravel::Result<Vec<(Role, u64)>> {
    let holders: Vec<u64> = RoleCapability::query()
        .filter(RoleCapability::capability.eq(capability))
        .get()
        .await?
        .into_iter()
        .map(|row| row.role_id)
        .collect();
    if holders.is_empty() {
        return Ok(Vec::new());
    }
    let roles = Role::query()
        .filter(Role::id.is_in(&holders) & Role::is_super.eq(false))
        .get()
        .await?;
    let ids: Vec<u64> = roles.iter().map(|role| role.id).collect();
    let rows = RoleCapability::query()
        .filter(RoleCapability::role_id.is_in(&ids))
        .get()
        .await?;
    let mut counted: Vec<(Role, u64)> = roles
        .into_iter()
        .map(|role| {
            let count = rows.iter().filter(|row| row.role_id == role.id).count() as u64;
            (role, count)
        })
        .collect();
    counted.sort_by(|(a, count_a), (b, count_b)| count_a.cmp(count_b).then(a.label.cmp(&b.label)));
    Ok(counted)
}

async fn pending(request: &AccessRequest) -> laravel::Result<()> {
    if request.status != "sent" {
        invalid!(request => "rbac.access.already_handled");
    }
    Ok(())
}

/// M45 « Accorder le rôle » : le rôle doit contenir le droit demandé ; s'il est déjà attribué,
/// la demande est simplement close.
pub async fn grant(
    me: &User,
    request: &mut AccessRequest,
    role_id: u64,
    message: Option<String>,
    origin: &Origin,
) -> laravel::Result<Role> {
    pending(request).await?;
    let capability = request.capability.clone().unwrap_or_default();
    let Some(role) = grantable_roles(&capability)
        .await?
        .into_iter()
        .map(|(role, _)| role)
        .find(|role| role.id == role_id)
    else {
        invalid!(role_id => "rbac.access.role_not_grantable");
    };
    let requester = User::find(request.user_id).await?.or_abort(404)?;
    if !requester.roles().query().filter(Role::id.eq(role.id)).exists().await? {
        assign_role::handle(me, &requester, &role, origin).await?;
    }
    let message = clean(message);
    update!(request {
        status: "granted",
        handled_by: Some(me.id),
        granted_role_id: Some(role.id),
        response_message: message.clone(),
        handled_at: Some(laravel::now().timestamp()),
    })
    .await?;
    origin
        .entry("access_request.granted")
        .target("user", requester.id)
        .after(json!({ "capability": capability, "role": role.label, "message": message }))
        .record()
        .await?;
    Ok(role)
}

/// M45 « Refuser » : la demande est close sans rien attribuer.
pub async fn refuse(
    me: &User,
    request: &mut AccessRequest,
    message: Option<String>,
    origin: &Origin,
) -> laravel::Result<()> {
    pending(request).await?;
    let message = clean(message);
    update!(request {
        status: "refused",
        handled_by: Some(me.id),
        response_message: message.clone(),
        handled_at: Some(laravel::now().timestamp()),
    })
    .await?;
    origin
        .entry("access_request.refused")
        .target("user", request.user_id)
        .after(json!({ "capability": request.capability, "message": message }))
        .record()
        .await
}
