use app::modules::audit::AuditLogEntry;
use app::modules::auth::{Role, RoleCapability, User};
use app::testing::{InertiaVisit, assert_module_page};
use laravel::model::{row, update};
use laravel::testing::prelude::*;

const MANAGER: &[&str] = &["admin.access", "rbac.view", "rbac.manage"];

async fn scopes_of(role: &Role) -> laravel::Result<Vec<(String, String)>> {
    let mut rows: Vec<(String, String)> = RoleCapability::query()
        .filter(RoleCapability::role_id.eq(role.id))
        .get()
        .await?
        .into_iter()
        .map(|row| (row.capability, row.scope))
        .collect();
    rows.sort();
    Ok(rows)
}

async fn role_codes(role_id: u64) -> laravel::Result<Vec<String>> {
    Ok(AuditLogEntry::query()
        .filter(AuditLogEntry::target_type.eq("role") & AuditLogEntry::target_id.eq(role_id))
        .order_by(AuditLogEntry::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|entry| entry.code)
        .collect())
}

#[laravel::test]
async fn the_roles_list_needs_rbac_view(app: Application) -> laravel::Result<()> {
    let outsider = User::factory()
        .with_role("support", &["admin.access", "users.view"])
        .create()
        .await?;
    let reader = User::factory()
        .with_role("auditor", &["admin.access", "rbac.view"])
        .create()
        .await?;
    User::factory().super_admin().create().await?;

    app.get("/admin/roles").acting_as(&outsider).await.assert_forbidden();

    let page = app
        .get("/admin/roles")
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "rbac/roles/index");
    let size = app::modules::capabilities().len();
    page.equals("catalog_size", json!(size))
        .equals("can_manage", json!(false));
    let roles = page
        .prop("roles")
        .and_then(|roles| roles["data"].as_array())
        .expect("roles");
    let super_admin = roles
        .iter()
        .find(|role| role["name"] == "super-admin")
        .expect("super-admin listé");
    assert_eq!(super_admin["users_count"], 1);
    assert_eq!(super_admin["permissions"].as_array().map(Vec::len), Some(size));
    assert_eq!(roles[0]["is_system"], true, "les rôles système d'abord");
    Ok(())
}

#[laravel::test]
async fn the_roles_list_is_paginated_searched_and_filtered_by_the_server(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    User::factory().with_role("comptable", &["users.view"]).create().await?;
    User::factory().with_role("support", &["users.view"]).create().await?;

    let page = app.get("/admin/roles").acting_as(&admin).await.assert_inertia();
    let all = page.prop("all").and_then(|all| all.as_array()).expect("all").len();
    let roles = page.prop("roles").expect("roles");
    assert_eq!(roles["total"], json!(all));
    assert_eq!(roles["from"], json!(1));
    assert_eq!(
        roles["links"].as_array().map(Vec::len),
        Some(1),
        "une seule page, un bouton"
    );

    let page = app
        .get("/admin/roles?search=compt")
        .acting_as(&admin)
        .await
        .assert_inertia();
    page.equals("search", json!("compt"));
    let roles = page.prop("roles").expect("roles");
    assert_eq!(roles["total"], json!(1));
    assert_eq!(roles["data"][0]["name"], json!("comptable"));
    assert_eq!(page.prop("all").and_then(|all| all.as_array()).map(Vec::len), Some(all));

    let page = app
        .get("/admin/roles?kind=system")
        .acting_as(&admin)
        .await
        .assert_inertia();
    page.equals("kind", json!("system"));
    let data = page
        .prop("roles")
        .and_then(|roles| roles["data"].as_array())
        .expect("roles");
    assert!(!data.is_empty() && data.iter().all(|role| role["is_system"] == true));

    let page = app
        .get("/admin/roles?kind=custom")
        .acting_as(&admin)
        .await
        .assert_inertia();
    let data = page
        .prop("roles")
        .and_then(|roles| roles["data"].as_array())
        .expect("roles");
    assert_eq!(data.len(), 2);

    let page = app
        .get("/admin/roles?kind=nimporte")
        .acting_as(&admin)
        .await
        .assert_inertia();
    page.equals("kind", json!(null));
    Ok(())
}

#[laravel::test]
async fn a_new_role_starts_empty_or_copies_an_existing_one(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("rbac-admin", MANAGER).create().await?;
    let source = Role::named("warehouse", "Magasinier", false).await?;
    RoleCapability::upsert(
        vec![row!(RoleCapability {
            role_id: source.id,
            capability: "users.view",
            scope: "team"
        })],
        (RoleCapability::role_id, RoleCapability::capability),
        [RoleCapability::scope],
    )
    .await?;

    let response = app
        .post("/admin/roles")
        .acting_as(&admin)
        .from("/admin/roles")
        .inertia(json!({ "label": "Acheteur", "description": "Passe les commandes.", "source_role_id": source.id }))
        .await;
    let buyer = Role::first_where(Role::name.eq("acheteur")).await?.expect("créé");
    response.assert_redirect_to(format!("/admin/roles/{}/edit", buyer.id));
    assert_eq!(buyer.description.as_deref(), Some("Passe les commandes."));
    assert_eq!(scopes_of(&buyer).await?, [("users.view".to_owned(), "team".to_owned())]);
    assert_eq!(role_codes(buyer.id).await?, ["role.created"]);

    app.post("/admin/roles")
        .acting_as(&admin)
        .from("/admin/roles")
        .inertia(json!({ "label": "Acheteur" }))
        .await
        .assert_redirect_back_with_errors(&["label"]);

    app.post("/admin/roles")
        .acting_as(&admin)
        .inertia(json!({ "label": "Évaluateur qualité" }))
        .await;
    let empty = Role::first_where(Role::name.eq("evaluateur-qualite"))
        .await?
        .expect("nom technique sans accents");
    assert!(scopes_of(&empty).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn saving_the_editor_replaces_rights_and_their_scopes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("rbac-admin", MANAGER).create().await?;
    let support = User::factory().with_role("support", &[]).create().await?;
    let role = Role::first_where(Role::name.eq("support")).await?.expect("rôle");
    let edit = format!("/admin/roles/{}/edit", role.id);

    app.get("/admin").acting_as(&support).await.assert_forbidden();

    app.put(format!("/admin/roles/{}", role.id))
        .acting_as(&admin)
        .from(&edit)
        .inertia(json!({
            "label": "Support",
            "description": "Tickets.",
            "permissions": [
                { "capability": "admin.access", "scope": "all" },
                { "capability": "users.view", "scope": "team" },
            ],
        }))
        .await
        .assert_redirect_to(&edit);
    assert_eq!(
        scopes_of(&role).await?,
        [
            ("admin.access".to_owned(), "all".to_owned()),
            ("users.view".to_owned(), "team".to_owned()),
        ]
    );
    app.get("/admin/users").acting_as(&support).await.assert_ok();
    assert_eq!(role_codes(role.id).await?, ["role.updated"]);

    app.put(format!("/admin/roles/{}", role.id))
        .acting_as(&admin)
        .from(&edit)
        .inertia(json!({ "label": "Support", "permissions": [{ "capability": "users.invite", "scope": "own" }] }))
        .await
        .assert_redirect_back_with_errors(&["permissions"]);
    app.put(format!("/admin/roles/{}", role.id))
        .acting_as(&admin)
        .from(&edit)
        .inertia(json!({ "label": "Support", "permissions": [{ "capability": "everything.forever", "scope": "all" }] }))
        .await
        .assert_redirect_back_with_errors(&["permissions"]);

    let page = app.get("/admin/roles").acting_as(&admin).await.assert_inertia();
    let roles = page
        .prop("roles")
        .and_then(|roles| roles["data"].as_array())
        .expect("roles");
    let listed = roles.iter().find(|row| row["id"] == role.id).expect("listé");
    assert_eq!(listed["updated_by"], json!(admin.name));
    Ok(())
}

#[laravel::test]
async fn system_roles_keep_their_name_and_the_administrator_is_read_only(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("rbac-admin", MANAGER).create().await?;
    let super_admin = Role::named(Role::SUPER_ADMIN, "Super administrateur", true).await?;
    let mut viewer = Role::named("viewer", "Lecteur", false).await?;
    update!(viewer { is_system: true }).await?;

    app.put(format!("/admin/roles/{}", super_admin.id))
        .acting_as(&admin)
        .inertia(json!({ "label": "Super administrateur", "permissions": [] }))
        .await
        .assert_forbidden();
    app.delete(format!("/admin/roles/{}", super_admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    let edit = format!("/admin/roles/{}/edit", viewer.id);
    app.put(format!("/admin/roles/{}", viewer.id))
        .acting_as(&admin)
        .from(&edit)
        .inertia(json!({ "label": "Observateur", "permissions": [] }))
        .await
        .assert_redirect_back_with_errors(&["label"]);
    app.put(format!("/admin/roles/{}", viewer.id))
        .acting_as(&admin)
        .from(&edit)
        .inertia(json!({ "label": "Lecteur", "permissions": [{ "capability": "audit.view", "scope": "all" }] }))
        .await
        .assert_redirect_to(&edit);

    let page = app
        .get(format!("/admin/roles/{}/edit", super_admin.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "rbac/roles/edit");
    page.equals("can.update", json!(false))
        .equals("can.delete", json!(false))
        .equals("can.delete_refusal", json!("rbac.role.system_locked"));
    Ok(())
}

#[laravel::test]
async fn duplicating_copies_rights_and_scopes_but_no_holder(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("rbac-admin", MANAGER).create().await?;
    User::factory()
        .with_role("accountant", &["users.view"])
        .create()
        .await?;
    let mut source = Role::first_where(Role::name.eq("accountant")).await?.expect("rôle");
    update!(source {
        description: Some("Factures.")
    })
    .await?;

    let response = app
        .post(format!("/admin/roles/{}/duplicates", source.id))
        .acting_as(&admin)
        .from(&format!("/admin/roles/{}/edit", source.id))
        .inertia(json!({ "label": "Comptable fournisseurs", "copy_description": true }))
        .await;
    let copy = Role::first_where(Role::name.eq("comptable-fournisseurs"))
        .await?
        .expect("copie");
    response.assert_redirect_to(format!("/admin/roles/{}/edit", copy.id));
    assert_eq!(copy.description.as_deref(), Some("Factures."));
    assert_eq!(scopes_of(&copy).await?, scopes_of(&source).await?);
    assert_eq!(copy.users().count().await?, 0);
    assert_eq!(role_codes(copy.id).await?, ["role.duplicated"]);

    let page = app
        .get(format!("/admin/roles/{}/edit", source.id))
        .acting_as(&admin)
        .await
        .assert_inertia();
    page.equals("role.users_count", json!(1))
        .equals("can.delete", json!(false))
        .equals("can.delete_refusal", json!("rbac.role.still_assigned_count?count=1"));
    assert_eq!(
        page.prop("members")
            .and_then(|members| members.as_array())
            .map(Vec::len),
        Some(1)
    );
    Ok(())
}

#[laravel::test]
async fn a_role_in_use_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("rbac-admin", MANAGER).create().await?;
    User::factory().with_role("support", &["admin.access"]).create().await?;
    let used = Role::first_where(Role::name.eq("support")).await?.expect("rôle");
    let unused = Role::named("unused", "Inutilisé", false).await?;

    app.delete(format!("/admin/roles/{}", used.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.delete(format!("/admin/roles/{}", unused.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/roles");
    assert!(Role::find(unused.id).await?.is_none());
    assert_eq!(role_codes(unused.id).await?, ["role.deleted"]);
    Ok(())
}

#[laravel::test]
async fn the_comparison_shows_two_roles_chosen_in_the_screen(app: Application) -> laravel::Result<()> {
    let reader = User::factory()
        .with_role("auditor", &["admin.access", "rbac.view"])
        .create()
        .await?;
    let accountant = Role::named("accountant", "Comptable", false).await?;
    let manager = Role::named("manager-ops", "Manager", false).await?;

    let page = app
        .get(format!("/admin/roles/compare?a={}&b={}", manager.id, accountant.id))
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "rbac/roles/compare");
    page.equals("a", json!(manager.id)).equals("b", json!(accountant.id));

    let page = app
        .get("/admin/roles/compare?a=999999")
        .acting_as(&reader)
        .await
        .assert_inertia();
    let a = page.prop("a").and_then(|a| a.as_u64()).expect("un rôle par défaut");
    let b = page.prop("b").and_then(|b| b.as_u64()).expect("un second rôle");
    assert_ne!(a, b);
    Ok(())
}

#[laravel::test]
async fn the_editor_saves_the_two_factor_requirement(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("rbac-admin", MANAGER).create().await?;
    User::factory().with_role("support", &[]).create().await?;
    let role = Role::first_where(Role::name.eq("support")).await?.expect("rôle");
    let edit = format!("/admin/roles/{}/edit", role.id);

    app.put(format!("/admin/roles/{}", role.id))
        .acting_as(&admin)
        .from(&edit)
        .inertia(json!({ "label": "support", "requires_two_factor": true, "permissions": [] }))
        .await
        .assert_redirect_to(&edit);
    assert!(Role::find_or_fail(role.id).await?.requires_two_factor);

    app.get(&edit)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("role.requires_two_factor", json!(true));
    Ok(())
}
