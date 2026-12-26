use app::modules::auth::{Role, User};
use app::testing::assert_module_page;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/app").await.assert_redirect_to("/login");
    app.get("/admin").await.assert_redirect_to("/login");

    let page = app.get("/login").await.assert_ok().assert_inertia();
    assert_module_page(&page, "auth/login");
}

#[laravel::test]
async fn a_wrong_password_is_rejected_in_french(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", member.email.as_str()), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "auth.login.failed")]);
    app.get("/app").await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn logging_in_opens_the_app_zone_without_admin_access(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    app.post("/login")
        .from("/login")
        .form([
            ("email", member.email.as_str()),
            ("password", "password"),
            ("remember", "1"),
        ])
        .await
        .assert_redirect_to("/app")
        .assert_authenticated_as(&member);
    Ok(())
}

#[laravel::test]
async fn logging_in_opens_the_admin_zone_with_admin_access(app: Application) -> laravel::Result<()> {
    let support = User::factory().with_role("support", &["admin.access"]).create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", support.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&support);
    Ok(())
}

#[laravel::test]
async fn logging_in_returns_to_the_page_asked_before(app: Application) -> laravel::Result<()> {
    let support = User::factory().with_role("support", &["admin.access"]).create().await?;

    let asked = app.get("/blog").await;
    asked.assert_redirect_to("/login");

    app.post("/login")
        .with_cookies_from(&asked)
        .from("/login")
        .form([("email", support.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/blog");
    Ok(())
}

#[laravel::test]
async fn a_logged_in_user_skips_the_login_page(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    let admin = User::factory().super_admin().create().await?;

    app.get("/login").acting_as(&member).await.assert_redirect_to("/app");
    app.get("/login").acting_as(&admin).await.assert_redirect_to("/admin");
    Ok(())
}

#[laravel::test]
async fn logging_out_ends_the_session(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    app.post("/logout")
        .acting_as(&member)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn the_demo_seeder_creates_both_accounts(app: Application) -> laravel::Result<()> {
    app::bootstrap::seeders::database().await?;

    let admin = User::first_where(User::email.eq("admin@example.com"))
        .await?
        .expect("admin");
    let member = User::first_where(User::email.eq("member@example.com"))
        .await?
        .expect("member");

    app.get("/admin").acting_as(&admin).await.assert_ok();
    app.get("/admin").acting_as(&member).await.assert_forbidden();
    Ok(())
}
