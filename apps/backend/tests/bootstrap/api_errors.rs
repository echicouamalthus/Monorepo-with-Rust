//! Le format d'erreur de l'API (02 §5.9, D-069, CA-22) : `{error: {key, code, fields}}` sous
//! `/api`, avec le code ERR du catalogue (05 §6) ; le web garde ses pages et ses redirections.

use app::modules::auth::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn api_errors_carry_a_key_and_a_code(app: Application) {
    app.get("/api/me")
        .header("accept", "application/json")
        .await
        .assert_unauthorized()
        .assert_json(json!({ "error": { "key": "core.error.unauthenticated", "code": "ERR-011", "fields": {} } }));

    app.get("/api/nothing-here")
        .header("accept", "application/json")
        .await
        .assert_not_found()
        .assert_json(json!({ "error": { "key": "core.error.not_found", "code": "ERR-090", "fields": {} } }));
}

#[laravel::test]
async fn a_validation_error_lists_its_fields(app: Application) {
    app.post("/api/auth/login")
        .json(json!({ "email": "pas-une-adresse" }))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "error": {
            "key": "core.error.validation",
            "code": "ERR-091",
            "fields": {
                "email": ["core.validation.email"],
                "password": ["core.validation.required"],
            },
        } }));
}

#[laravel::test]
async fn web_errors_keep_their_pages(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    app.get("/admin/users")
        .acting_as(&member)
        .await
        .assert_forbidden()
        .assert_inertia()
        .equals("error", json!({ "status": 403, "message": "Forbidden" }));
    Ok(())
}
