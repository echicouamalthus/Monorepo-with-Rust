//! Demandes d'accès (D-120) : M06 depuis un écran 403, S43 et la décision M45.

use app::modules::audit::AuditLogEntry;
use app::modules::auth::{Role, User};
use app::modules::rbac::models::AccessRequest;
use app::testing::{InertiaVisit, assert_module_page};
use laravel::testing::prelude::*;

const MANAGER: &[&str] = &["admin.access", "rbac.view", "rbac.manage", "rbac.assign"];
/// Gère les rôles sans pouvoir les attribuer (D-121) : il ne peut que refuser.
const REFUSER: &[&str] = &["admin.access", "rbac.view", "rbac.manage"];

async fn codes(code: &str) -> laravel::Result<usize> {
    Ok(AuditLogEntry::query()
        .filter(AuditLogEntry::code.eq(code))
        .get()
        .await?
        .len())
}

async fn send(app: &Application, user: &User, capability: &str) {
    app.post("/access-requests")
        .acting_as(user)
        .from("/admin/audit")
        .inertia(json!({
            "capability": capability,
            "path": "/admin/audit",
            "screen": "audit.nav.module",
            "message": "Pour préparer la revue trimestrielle.",
        }))
        .await
        .assert_redirect_to("/admin/audit");
}

#[laravel::test]
async fn a_refused_screen_sends_one_request_per_right(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role("comptable", &["users.view"]).create().await?;

    send(&app, &member, "audit.view").await;
    send(&app, &member, "audit.view").await;

    let requests = AccessRequest::query().get().await?;
    assert_eq!(requests.len(), 1, "une demande en attente n'est pas dupliquée");
    assert_eq!(requests[0].status, "sent");
    assert_eq!(requests[0].capability.as_deref(), Some("audit.view"));
    assert_eq!(requests[0].screen.as_deref(), Some("audit.nav.module"));
    assert_eq!(codes("access_request.sent").await?, 1);

    app.post("/access-requests")
        .acting_as(&member)
        .from("/admin/audit")
        .inertia(json!({ "capability": "nimporte.quoi", "path": "/admin/audit" }))
        .await
        .assert_redirect_back_with_errors(&["capability"]);
    Ok(())
}

#[laravel::test]
async fn the_requests_screen_needs_rbac_manage(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role("comptable", &[]).create().await?;
    let reader = User::factory()
        .with_role("auditor", &["admin.access", "rbac.view"])
        .create()
        .await?;
    let manager = User::factory().with_role("rbac-admin", MANAGER).create().await?;
    send(&app, &member, "audit.view").await;

    app.get("/admin/roles/access-requests")
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.get("/admin/roles")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("pending_access_requests", json!(null));
    app.get("/admin/roles")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("pending_access_requests", json!(1));

    let page = app
        .get("/admin/roles/access-requests")
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "rbac/access_requests/index");
    page.equals("tab", json!("pending"))
        .equals("pending_count", json!(1))
        .equals("handled_count", json!(0))
        .equals("requests.data.0.right.code", json!("audit.view"))
        .equals("requests.data.0.screen", json!(["audit.nav.module"]))
        .equals("requests.data.0.roles", json!(["comptable"]));
    Ok(())
}

#[laravel::test]
async fn granting_assigns_a_role_that_holds_the_right(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role("comptable", &[]).create().await?;
    let manager = User::factory().with_role("rbac-admin", MANAGER).create().await?;
    User::factory()
        .with_role("auditeur", &["admin.access", "audit.view"])
        .create()
        .await?;
    let auditor = Role::first_where(Role::name.eq("auditeur")).await?.expect("rôle");
    let accountant = Role::first_where(Role::name.eq("comptable")).await?.expect("rôle");
    send(&app, &member, "audit.view").await;
    let request = AccessRequest::query().first().await?.expect("demande");
    let page = app
        .get("/admin/roles/access-requests")
        .acting_as(&manager)
        .await
        .assert_inertia();
    page.equals("requests.data.0.grantable.0.id", json!(auditor.id));

    app.post(format!("/admin/roles/access-requests/{}/grants", request.id))
        .acting_as(&manager)
        .from("/admin/roles/access-requests")
        .inertia(json!({ "role_id": accountant.id }))
        .await
        .assert_redirect_back_with_errors(&["role_id"]);

    app.post(format!("/admin/roles/access-requests/{}/grants", request.id))
        .acting_as(&manager)
        .from("/admin/roles/access-requests")
        .inertia(json!({ "role_id": auditor.id, "message": "Accordé pour la revue." }))
        .await
        .assert_redirect_to("/admin/roles/access-requests");

    let request = AccessRequest::find(request.id).await?.expect("demande");
    assert_eq!(request.status, "granted");
    assert_eq!(request.granted_role_id, Some(auditor.id));
    assert_eq!(request.handled_by, Some(manager.id));
    assert_eq!(request.response_message.as_deref(), Some("Accordé pour la revue."));
    let roles: Vec<String> = member.roles().get().await?.into_iter().map(|role| role.name).collect();
    assert!(roles.contains(&"auditeur".to_owned()));
    assert_eq!(codes("access_request.granted").await?, 1);

    app.post(format!("/admin/roles/access-requests/{}/refusals", request.id))
        .acting_as(&manager)
        .from("/admin/roles/access-requests")
        .inertia(json!({}))
        .await
        .assert_redirect_back_with_errors(&["request"]);
    Ok(())
}

#[laravel::test]
async fn refusing_keeps_the_reply_with_the_request(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role("comptable", &[]).create().await?;
    let manager = User::factory().with_role("rbac-admin", MANAGER).create().await?;
    send(&app, &member, "audit.view").await;
    let request = AccessRequest::query().first().await?.expect("demande");

    app.post(format!("/admin/roles/access-requests/{}/refusals", request.id))
        .acting_as(&manager)
        .from("/admin/roles/access-requests")
        .inertia(json!({ "message": "Pas nécessaire pour votre poste." }))
        .await
        .assert_redirect_to("/admin/roles/access-requests");

    let request = AccessRequest::find(request.id).await?.expect("demande");
    assert_eq!(request.status, "refused");
    assert_eq!(request.granted_role_id, None);
    assert_eq!(
        request.response_message.as_deref(),
        Some("Pas nécessaire pour votre poste.")
    );
    assert_eq!(codes("access_request.refused").await?, 1);

    let page = app
        .get("/admin/roles/access-requests?tab=handled")
        .acting_as(&manager)
        .await
        .assert_inertia();
    page.equals("tab", json!("handled"))
        .equals("requests.data.0.status", json!("refused"))
        .equals(
            "requests.data.0.response_message",
            json!("Pas nécessaire pour votre poste."),
        );
    Ok(())
}

// couvre: D-121 (accorder = attribuer un rôle, il faut aussi `rbac.assign`)
#[laravel::test]
async fn granting_needs_the_right_to_assign_roles(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role("comptable", &[]).create().await?;
    let refuser = User::factory().with_role("roles-only", REFUSER).create().await?;
    User::factory()
        .with_role("auditeur", &["admin.access", "audit.view"])
        .create()
        .await?;
    let auditor = Role::first_where(Role::name.eq("auditeur")).await?.expect("rôle");
    send(&app, &member, "audit.view").await;
    let request = AccessRequest::query().first().await?.expect("demande");

    app.get("/admin/roles/access-requests")
        .acting_as(&refuser)
        .await
        .assert_inertia()
        .equals("can_grant", json!(false));

    app.post(format!("/admin/roles/access-requests/{}/grants", request.id))
        .acting_as(&refuser)
        .from("/admin/roles/access-requests")
        .inertia(json!({ "role_id": auditor.id }))
        .await
        .assert_forbidden();
    let roles: Vec<String> = member.roles().get().await?.into_iter().map(|role| role.name).collect();
    assert!(!roles.contains(&"auditeur".to_owned()), "aucun rôle attribué");

    app.post(format!("/admin/roles/access-requests/{}/refusals", request.id))
        .acting_as(&refuser)
        .from("/admin/roles/access-requests")
        .inertia(json!({}))
        .await
        .assert_redirect_to("/admin/roles/access-requests");
    Ok(())
}

// couvre: D-121 (5 envois par minute et par compte)
#[laravel::test]
async fn sending_is_limited_to_five_requests_a_minute(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role("comptable", &[]).create().await?;
    for capability in ["audit.view", "users.view", "users.invite", "users.import", "rbac.view"] {
        send(&app, &member, capability).await;
    }
    app.post("/access-requests")
        .acting_as(&member)
        .from("/admin/audit")
        .inertia(json!({ "capability": "audit.export", "path": "/admin/audit" }))
        .await
        .assert_redirect_back_with_errors(&["capability"]);
    assert_eq!(AccessRequest::query().get().await?.len(), 5);
    Ok(())
}
