use app::modules::audit::AuditLogEntry;
use app::modules::auth::User;
use laravel::testing::prelude::*;

const IMPERSONATOR: &[&str] = &["admin.access", "users.view", "users.impersonate"];

#[laravel::test]
async fn an_admin_acts_as_a_user_then_comes_back(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("support", IMPERSONATOR).create().await?;
    let target = User::factory().create().await?;

    let started = app
        .post(format!("/admin/users/{}/impersonate", target.id))
        .acting_as(&admin)
        .await;
    started.assert_redirect_to("/app").assert_authenticated_as(&target);

    let home = app.get("/app").with_cookies_from(&started).await;
    home.assert_inertia()
        .equals("user.id", json!(target.id))
        .equals("impersonation.impersonator.id", json!(admin.id));

    let stopped = app.delete("/impersonation").with_cookies_from(&home).await;
    stopped
        .assert_redirect_to("/admin/users")
        .assert_authenticated_as(&admin);

    app.get("/app")
        .with_cookies_from(&stopped)
        .await
        .assert_inertia()
        .equals("user.id", json!(admin.id))
        .equals("impersonation", json!(null));
    Ok(())
}

#[laravel::test]
async fn coming_back_returns_to_the_starting_page_and_both_ends_are_audited(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("support", IMPERSONATOR).create().await?;
    let target = User::factory().create().await?;

    let started = app
        .post(format!("/admin/users/{}/impersonate", target.id))
        .header("referer", "http://localhost/admin/users?statuses=active")
        .acting_as(&admin)
        .await;
    let home = app.get("/app").with_cookies_from(&started).await;
    home.assert_inertia()
        .has("impersonation.started_at")
        .equals("user.team", json!(null));

    app.delete("/impersonation")
        .with_cookies_from(&home)
        .await
        .assert_redirect_to("/admin/users?statuses=active");

    let entries = AuditLogEntry::query()
        .filter(AuditLogEntry::target_id.eq(target.id))
        .order_by(AuditLogEntry::id.asc())
        .get()
        .await?;
    let logged: Vec<(String, Option<u64>)> = entries.into_iter().map(|entry| (entry.code, entry.actor_id)).collect();
    assert_eq!(
        logged,
        [
            ("user.impersonation_started".to_owned(), Some(admin.id)),
            ("user.impersonation_stopped".to_owned(), Some(admin.id)),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn a_foreign_referer_is_not_followed(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("support", IMPERSONATOR).create().await?;
    let target = User::factory().create().await?;

    let started = app
        .post(format!("/admin/users/{}/impersonate", target.id))
        .header("referer", "https://evil.example//admin")
        .acting_as(&admin)
        .await;
    app.delete("/impersonation")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/admin/users");
    Ok(())
}

#[laravel::test]
async fn a_second_impersonation_must_wait(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role("support", IMPERSONATOR).create().await?;
    let first = User::factory().with_role("support", IMPERSONATOR).create().await?;
    let second = User::factory().create().await?;

    let started = app
        .post(format!("/admin/users/{}/impersonate", first.id))
        .acting_as(&admin)
        .await;
    started.assert_authenticated_as(&first);

    app.post(format!("/admin/users/{}/impersonate", second.id))
        .with_cookies_from(&started)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn impersonation_is_refused_on_self_super_admins_and_without_the_capability(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().with_role("support", IMPERSONATOR).create().await?;
    let boss = User::factory().super_admin().create().await?;
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    let target = User::factory().create().await?;

    app.post(format!("/admin/users/{}/impersonate", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.post(format!("/admin/users/{}/impersonate", boss.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.post(format!("/admin/users/{}/impersonate", target.id))
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn stopping_without_impersonation_is_a_conflict(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/impersonation").acting_as(&user).await.assert_status(409);
    Ok(())
}
