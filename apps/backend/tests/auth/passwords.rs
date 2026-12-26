//! S07 (mot de passe temporaire à remplacer) et S04 (lien de réinitialisation).

use app::modules::auth::{Role, User};
use app::modules::users::mail::Notice;
use app::testing::{InertiaVisit, assert_module_page};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_temporary_password_must_be_replaced_first(app: Application) -> laravel::Result<()> {
    let nina = User::factory()
        .named("Nina", "Kouamé")
        .with_role(Role::MEMBER, &[])
        .must_change_password()
        .create()
        .await?;

    app.get("/app")
        .acting_as(&nina)
        .await
        .assert_redirect_to("/password/change");
    let page = app
        .get("/password/change")
        .acting_as(&nina)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "auth/password_change");

    app.put("/password/change")
        .acting_as(&nina)
        .from("/password/change")
        .inertia(json!({ "first_name": "Nina", "last_name": "Kouamé", "password": "court", "password_confirmation": "court" }))
        .await
        .assert_redirect_back_with_errors(&["password"]);

    app.put("/password/change")
        .acting_as(&nina)
        .from("/password/change")
        .inertia(json!({
            "first_name": "Nina", "last_name": "Kouamé-Yao",
            "password": "un-mot-de-passe-long", "password_confirmation": "un-mot-de-passe-long"
        }))
        .await
        .assert_redirect_to("/app")
        .assert_session_has("status", "auth.password.changed");

    let nina = User::find_or_fail(nina.id).await?;
    assert!(!nina.must_change_password);
    assert_eq!(nina.name, "Nina Kouamé-Yao");
    app.get("/app").acting_as(&nina).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_reset_link_sets_a_new_password_and_logs_in(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let manager = User::factory()
        .with_role("manager", &["admin.access", "users.view", "users.reset_password"])
        .create()
        .await?;
    let kofi = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    app.post(format!("/admin/users/{}/password-reset", kofi.id))
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "method": "link", "sign_out": false }))
        .await
        .assert_redirect_to("/admin/users");
    let queued = mail.queued::<Notice>();
    let url = queued[0].mailable().button.as_ref().expect("un bouton").url.clone();
    let path = url.split("/reset-password/").nth(1).expect("le chemin");
    let token = path.split('?').next().expect("le jeton").to_owned();

    let page = app
        .get(format!("/reset-password/{token}?email={}", kofi.email))
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "auth/reset_password");
    page.equals("valid", json!(true));

    app.post("/reset-password")
        .from("/login")
        .inertia(json!({
            "token": "faux", "email": kofi.email,
            "password": "un-mot-de-passe-long", "password_confirmation": "un-mot-de-passe-long"
        }))
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post("/reset-password")
        .inertia(json!({
            "token": token, "email": kofi.email,
            "password": "un-mot-de-passe-long", "password_confirmation": "un-mot-de-passe-long"
        }))
        .await
        .assert_redirect_to("/app")
        .assert_session_has("status", "auth.reset.done");
    Ok(())
}
