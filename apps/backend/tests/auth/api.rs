use app::modules::auth::{Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_token_gives_access_to_me_until_logout(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_role("support", &["admin.access"]).create().await?;

    let response = app
        .post("/api/auth/login")
        .json(json!({ "email": user.email, "password": "password", "device_name": "Pixel" }))
        .await;
    response.assert_ok();
    let token = response.json()["token"].as_str().expect("token").to_owned();

    app.get("/api/me").token(&token).await.assert_ok().assert_json(json!({
        "user": { "id": user.id, "email": user.email },
        "is_super": false,
        "capabilities": ["admin.access"],
    }));

    app.post("/api/auth/logout").token(&token).await.assert_no_content();
    app.get("/api/me").token(&token).await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn wrong_credentials_get_no_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    app.post("/api/auth/login")
        .json(json!({ "email": user.email, "password": "wrong", "device_name": "Pixel" }))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "error": {
            "key": "auth.login.failed",
            "code": "ERR-001",
            "fields": { "email": ["auth.login.failed"] },
        } }));
    Ok(())
}

#[laravel::test]
async fn me_requires_a_token(app: Application) {
    app.get("/api/me")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/me").token("not-a-token").await.assert_unauthorized();
}
