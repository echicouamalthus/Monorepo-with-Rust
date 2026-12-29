use app::modules::auth::{Role, User, UserStatus};
use app::modules::teams::models::Team;
use app::testing::{InertiaVisit, assert_module_page};
use laravel::model::create;
use laravel::testing::prelude::*;

const ALL_USERS: &[&str] = &[
    "admin.access",
    "users.view",
    "users.invite",
    "users.update",
    "users.suspend",
];

#[laravel::test]
async fn the_list_needs_users_view(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;

    app.get("/admin/users").acting_as(&member).await.assert_forbidden();

    let page = app
        .get("/admin/users")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "users/users/index");
    page.has_count("users.data", 2)
        .equals("users.total", json!(2))
        .equals("users.from", json!(1))
        .equals("users.to", json!(2))
        .has_count("users.links", 1)
        .equals("users.links.0.active", json!(true));
    Ok(())
}

#[laravel::test]
async fn the_list_searches_by_name_or_email(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    create!(User::factory() { name: "Zoé Martin", email: "zoe@example.com" }).await?;
    create!(User::factory() { name: "Yann", email: "yann.martin@example.com" }).await?;

    app.get("/admin/users?search=martin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 2)
        .equals("search", json!("martin"));
    app.get("/admin/users?search=ZOE")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 1)
        .equals("users.data.0.name", json!("Zoé Martin"));
    Ok(())
}

#[laravel::test]
async fn a_viewer_cannot_invite_update_or_suspend(app: Application) -> laravel::Result<()> {
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    let other = User::factory().create().await?;

    app.post("/admin/users")
        .acting_as(&viewer)
        .inertia(json!({ "mode": "invite", "entries": [{ "email": "x@example.com" }], "role_ids": [] }))
        .await
        .assert_forbidden();
    app.put(format!("/admin/users/{}", other.id))
        .acting_as(&viewer)
        .inertia(json!({ "first_name": "X", "last_name": "Y", "email": other.email }))
        .await
        .assert_forbidden();
    app.post(format!("/admin/users/{}/suspension", other.id))
        .acting_as(&viewer)
        .inertia(json!({ "reason_id": 1, "reactivation": "manual" }))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn no_account_is_deleted_or_edited_in_a_separate_form(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", ALL_USERS).create().await?;
    let user = User::factory().create().await?;

    app.delete(format!("/admin/users/{}", user.id))
        .acting_as(&manager)
        .await
        .assert_status(405);
    app.get(format!("/admin/users/{}/edit", user.id))
        .acting_as(&manager)
        .await
        .assert_not_found();
    assert!(User::find(user.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn the_list_filters_by_role_and_status_and_counts_accounts(app: Application) -> laravel::Result<()> {
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    User::factory()
        .with_role("sales", &[])
        .status(UserStatus::Suspended)
        .create()
        .await?;
    User::factory().with_role("sales", &[]).create().await?;
    let sales = Role::first_where(Role::name.eq("sales")).await?.expect("rôle sales");

    let page = app
        .get("/admin/users")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia();
    page.equals("selected_statuses", json!([]))
        .equals("selected_roles", json!([]))
        .equals("stats.accounts", json!(3))
        .equals("stats.active", json!(2))
        .equals("stats.suspended", json!(1))
        .has_count("status_options", 4)
        .equals(
            "status_options.0",
            json!({ "value": "active", "label": "users.status.active", "count": 2 }),
        )
        .equals("status_options.2.count", json!(1))
        .has_count("role_options", 2)
        .equals("role_options.0.value", json!(sales.id.to_string()))
        .equals("role_options.0.count", json!(2));

    let page = app
        .get(format!("/admin/users?roles={}&status=suspended", sales.id))
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia();
    page.has_count("users.data", 1)
        .equals("users.data.0.status", json!("suspended"))
        .equals("selected_roles", json!([sales.id.to_string()]))
        .equals("selected_statuses", json!(["suspended"]));

    let viewer_role = Role::first_where(Role::name.eq("viewer")).await?.expect("rôle viewer");
    let page = app
        .get(format!("/admin/users?roles={},{},9999", sales.id, viewer_role.id))
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia();
    page.has_count("users.data", 3).has_count("selected_roles", 2);

    let page = app
        .get("/admin/users?status=unknown")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia();
    page.equals("selected_statuses", json!([])).has_count("users.data", 3);

    let page = app
        .get("/admin/users?status=suspended,active")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia();
    page.equals("selected_statuses", json!(["active", "suspended"]))
        .has_count("users.data", 3);
    Ok(())
}

#[laravel::test]
async fn the_list_sends_the_four_indicators_and_the_tab_counts(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    User::factory().status(UserStatus::Suspended).create().await?;
    create!(Team { name: "Finance" }).await?;
    let ventes = create!(Team { name: "Ventes" }).await?;

    let page = app
        .get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    page.equals("stats.accounts", json!(2))
        .equals("stats.suspended", json!(1))
        .equals("stats.pending_invitations", json!(0))
        .equals("stats.oldest_invitation_days", json!(null))
        .equals("stats.teams", json!(2))
        // Seul l'admin est actif, et sans double authentification.
        .equals("stats.without_mfa", json!(1))
        .equals("tab_counts.0", json!({ "route": "/admin/users", "count": 2 }))
        .equals(
            "tab_counts.2",
            json!({ "route": "/admin/users/invitations", "count": 0 }),
        )
        .has_count("team_options", 2)
        .equals(
            "team_options.1",
            json!({ "value": ventes.id.to_string(), "label": "Ventes", "count": 0 }),
        )
        .equals("phone_prefix", json!("+225"));
    let users = page.prop("users.data").expect("la liste");
    let row = users
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"] == json!(admin.id)))
        .expect("la ligne de l'admin");
    assert_eq!(row["roles"][0]["is_system"], json!(true));
    assert_eq!(row["team"], json!(null));
    Ok(())
}
