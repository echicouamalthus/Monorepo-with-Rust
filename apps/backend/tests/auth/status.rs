//! RG-03 : seul un compte actif ouvre une session ; la connexion note la date (S20).

use app::modules::auth::{Role, User, UserStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_an_active_account_logs_in_on_the_web(app: Application) -> laravel::Result<()> {
    for (status, key) in [
        (UserStatus::Suspended, "auth.login.suspended"),
        (UserStatus::Deactivated, "auth.login.deactivated"),
        (UserStatus::Invited, "auth.login.not_activated"),
    ] {
        let user = User::factory().status(status).create().await?;
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "password")])
            .await
            .assert_redirect_back_with_errors(&["email"])
            .assert_invalid_messages(&[("email", key)]);
        app.get("/app").await.assert_redirect_to("/login");
    }
    Ok(())
}

#[laravel::test]
async fn logging_in_records_the_date_and_ignores_the_case_of_the_email(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    assert!(member.last_login_at.is_none());

    app.post("/login")
        .from("/login")
        .form([
            ("email", member.email.to_uppercase().as_str()),
            ("password", "password"),
        ])
        .await
        .assert_redirect_to("/app")
        .assert_authenticated_as(&member);

    let member = User::find_or_fail(member.id).await?;
    assert!(member.last_login_at.is_some());
    Ok(())
}

#[laravel::test]
async fn a_suspended_account_gets_no_api_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().status(UserStatus::Suspended).create().await?;

    app.post("/api/auth/login")
        .json(json!({ "email": user.email, "password": "password", "device_name": "Pixel" }))
        .await
        .assert_forbidden()
        .assert_json(json!({ "error": { "key": "auth.login.suspended", "code": "ERR-003", "fields": {} } }));
    Ok(())
}
