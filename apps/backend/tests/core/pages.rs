use app::modules::auth::{Role, User};
use app::testing::assert_module_page;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_showcase_is_public_and_leads_to_the_login(app: Application) {
    let page = app.get("/").await.assert_ok().assert_inertia();
    assert_module_page(&page, "core/site/home");
    page.equals("space", json!(null));
}

#[laravel::test]
async fn the_showcase_leads_a_logged_in_user_to_their_space(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let support = User::factory().with_role("support", &["admin.access"]).create().await?;

    app.get("/")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("space", json!("/app"));
    app.get("/")
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("space", json!("/admin"));
    Ok(())
}

#[laravel::test]
async fn the_app_zone_opens_on_the_home_page(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    let page = app.get("/app").acting_as(&member).await.assert_ok().assert_inertia();
    assert_module_page(&page, "core/home");
    Ok(())
}

#[laravel::test]
async fn the_admin_zone_opens_on_its_dashboard_for_a_super_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;

    let page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_inertia();
    assert_module_page(&page, "core/admin/home");
    Ok(())
}

#[laravel::test]
async fn the_admin_zone_is_forbidden_without_admin_access(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    let page = app
        .get("/admin")
        .acting_as(&member)
        .await
        .assert_forbidden()
        .assert_inertia();
    assert_module_page(&page, "core/error");
    page.equals("denied.title", json!("core.denied.admin"))
        .equals("denied.permission", json!("users.grid_column.view"));
    Ok(())
}

#[laravel::test]
async fn a_refused_screen_tells_which_permission_is_missing(app: Application) -> laravel::Result<()> {
    let support = User::factory()
        .with_role("support", &["admin.access", "users.view"])
        .create()
        .await?;

    let page = app
        .get("/admin/roles")
        .acting_as(&support)
        .await
        .assert_forbidden()
        .assert_inertia();
    page.equals("denied.title", json!("rbac.nav.denied"))
        .equals("denied.resource", json!("rbac.grid.roles"))
        .equals("denied.permission", json!("users.grid_column.view"))
        .equals("denied.roles", json!(["support"]));

    app.get("/admin/users")
        .acting_as(&support)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("denied", json!(null));
    Ok(())
}

#[laravel::test]
async fn a_role_granting_admin_access_opens_the_admin_zone(app: Application) -> laravel::Result<()> {
    let support = User::factory().with_role("support", &["admin.access"]).create().await?;

    app.get("/admin").acting_as(&support).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn an_unknown_url_renders_the_core_error_page(app: Application) {
    let page = app.get("/nope").await.assert_not_found().assert_inertia();
    assert_module_page(&page, "core/error");
}

#[laravel::test]
async fn guests_receive_empty_shared_props(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .has("name")
        .equals("user", json!(null))
        .equals("authz", json!([]))
        .equals("flash.status", json!(null));
}

#[laravel::test]
async fn a_super_admin_receives_every_capability(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;

    app.get("/app")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(
            "user",
            json!({ "id": admin.id, "name": admin.name, "email": admin.email, "role": "Super administrateur", "avatar_url": null, "team": null }),
        )
        .equals("authz", json!(app::modules::capabilities()));
    Ok(())
}

#[laravel::test]
async fn a_member_receives_only_the_capabilities_of_its_roles(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let support = User::factory().with_role("support", &["admin.access"]).create().await?;

    app.get("/app")
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("authz", json!([]));
    app.get("/app")
        .acting_as(&support)
        .await
        .assert_inertia()
        .equals("authz", json!(["admin.access"]));
    Ok(())
}
