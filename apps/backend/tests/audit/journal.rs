//! Le journal d'audit (S50, S51) et son export CSV (M50, D-119).

use app::modules::audit::AuditLogEntry;
use app::modules::auth::{Role, User};
use app::modules::core::audit::Origin;
use app::testing::assert_module_page;
use laravel::testing::prelude::*;

async fn seed(admin: &User) -> laravel::Result<u64> {
    let role = Role::named("comptable", "Comptable", false).await?;
    Origin {
        actor_id: Some(admin.id),
        ip_address: Some("196.47.12.8".to_owned()),
        user_agent: None,
    }
    .entry("role.updated")
    .target("role", role.id)
    .before(json!({ "label": "Compta" }))
    .after(json!({ "label": "Comptable" }))
    .record()
    .await?;
    Origin::system().entry("invitation.expired").record().await?;
    Ok(role.id)
}

#[laravel::test]
async fn the_journal_needs_audit_view(app: Application) -> laravel::Result<()> {
    let outsider = User::factory()
        .with_role("support", &["admin.access", "users.view"])
        .create()
        .await?;
    let reader = User::factory()
        .with_role("auditor", &["admin.access", "audit.view"])
        .create()
        .await?;

    app.get("/admin/audit").acting_as(&outsider).await.assert_forbidden();

    let page = app
        .get("/admin/audit")
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "audit/index");
    page.equals("can_export", json!(false))
        .equals("filters.period", json!("30"))
        .equals("retention_months", json!(12));

    app.get("/admin/audit/export")
        .acting_as(&reader)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_journal_is_filtered_and_opens_an_entry(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    let role_id = seed(&admin).await?;

    let page = app
        .get("/admin/audit?action=roles")
        .acting_as(&admin)
        .await
        .assert_inertia();
    page.equals("entries.total", json!(1))
        .equals("entries.data.0.phrase", json!("audit.event.role_updated"))
        .equals("entries.data.0.target", json!("Comptable"))
        .equals("entries.data.0.ip_address", json!("196.47.12.8"))
        .equals("selected", json!(null));

    let page = app
        .get("/admin/audit?actor=system")
        .acting_as(&admin)
        .await
        .assert_inertia();
    page.equals("entries.total", json!(1))
        .equals("entries.data.0.actor.kind", json!("system"));

    let entry = AuditLogEntry::first_where(AuditLogEntry::code.eq("role.updated"))
        .await?
        .expect("entrée");
    let page = app
        .get(format!("/admin/audit/{}?action=roles", entry.id))
        .acting_as(&admin)
        .await
        .assert_inertia();
    page.equals("selected.id", json!(entry.id))
        .equals("selected.title", json!("audit.event.role_updated_title"))
        .equals("selected.open_url", json!(format!("/admin/roles/{role_id}/edit")))
        .equals("selected.close_url", json!("/admin/audit?action=roles&period=30"))
        .equals("selected.changes.0.field", json!(["audit.field.label"]))
        .equals("selected.changes.0.before", json!("Compta"))
        .equals("selected.changes.0.after", json!("Comptable"));
    Ok(())
}

#[laravel::test]
async fn the_export_is_a_csv_and_is_itself_recorded(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    seed(&admin).await?;

    let response = app
        .get("/admin/audit/export?action=roles&period=30&ip=0")
        .acting_as(&admin)
        .await;
    response.assert_ok();
    response.assert_header_contains("content-disposition", "journal-audit-");
    let csv = response.text();
    assert!(csv.starts_with('\u{feff}'), "BOM pour Excel");
    assert!(csv.contains("Comptable"));
    assert!(!csv.contains("196.47.12.8"), "sans les adresses IP");
    assert_eq!(csv.trim_end().lines().count(), 2, "l'en-tête et une ligne");

    let exported = AuditLogEntry::first_where(AuditLogEntry::code.eq("audit.exported")).await?;
    assert!(exported.is_some());
    Ok(())
}
