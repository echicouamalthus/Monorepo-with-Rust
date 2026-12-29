//! Les paramètres de l'organisation (05 §3.6, D-078) : une clé absente ou hors bornes vaut sa
//! valeur par défaut, une clé enregistrée change ce que voient les écrans.

use app::modules::auth::{Role, User};
use app::modules::settings::Setting;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::Value;

async fn set(key: &str, value: Value) -> laravel::Result<()> {
    create!(Setting {
        key,
        value,
        updated_by: None::<u64>,
    })
    .await?;
    Ok(())
}

async fn manager() -> laravel::Result<User> {
    User::factory()
        .with_role("chef", &["admin.access", "users.view", "users.invite"])
        .create()
        .await
}

#[laravel::test]
async fn without_settings_the_screens_keep_the_defaults(app: Application) -> laravel::Result<()> {
    app.get("/admin/users")
        .acting_as(&manager().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("ttl_days", json!(7))
        .equals("phone_prefix", json!("+225"))
        .equals("password_min_length", json!(12))
        .equals("theme", json!("dark"))
        .equals("locale", json!("fr"));
    Ok(())
}

#[laravel::test]
async fn stored_settings_change_what_the_screens_show(app: Application) -> laravel::Result<()> {
    set("auth.invitation_ttl_days", json!(14)).await?;
    set("general.phone_country", json!("SN")).await?;
    set("auth.password_min_length", json!(16)).await?;
    set("appearance.default_theme", json!("light")).await?;
    set("general.default_locale", json!("en")).await?;

    app.get("/admin/users")
        .acting_as(&manager().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("ttl_days", json!(14))
        .equals("phone_prefix", json!("+221"))
        .equals("password_min_length", json!(16))
        .equals("theme", json!("light"))
        .equals("locale", json!("en"));

    // Le choix du visiteur passe avant celui de l'organisation.
    app.get("/")
        .cookie("locale", "fr")
        .cookie("theme", "dark")
        .await
        .assert_inertia()
        .equals("locale", json!("fr"))
        .equals("theme", json!("dark"));
    Ok(())
}

#[laravel::test]
async fn a_value_out_of_bounds_falls_back_to_the_default(app: Application) -> laravel::Result<()> {
    set("auth.invitation_ttl_days", json!(99)).await?;
    set("auth.password_min_length", json!(4)).await?;
    set("general.phone_country", json!("XX")).await?;

    app.get("/admin/users")
        .acting_as(&manager().await?)
        .await
        .assert_inertia()
        .equals("ttl_days", json!(7))
        .equals("password_min_length", json!(12))
        .equals("phone_prefix", json!("+225"));
    Ok(())
}

#[laravel::test]
async fn new_passwords_follow_the_minimum_length(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let change = |password: &'static str| {
        app.put("/account/password").acting_as(&member).from("/account").form([
            ("current_password", "password"),
            ("password", password),
            ("password_confirmation", password),
        ])
    };

    change("onze-lettre")
        .await
        .assert_redirect_back_with_errors(&["password"]);

    set("auth.password_min_length", json!(16)).await?;
    change("treize-lettres")
        .await
        .assert_redirect_back_with_errors(&["password"]);
    change("seize-lettres-ok")
        .await
        .assert_redirect_to("/account")
        .assert_session_has("status", "auth.password.updated");
    Ok(())
}

#[laravel::test]
async fn the_organization_can_require_two_factor_from_everyone(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    app.get("/app").acting_as(&member).await.assert_ok();

    let mut role = Role::first_where(Role::name.eq(Role::MEMBER)).await?.expect("le rôle");
    update!(role {
        requires_two_factor: false
    })
    .await?;
    set("auth.two_factor_required", json!(true)).await?;
    app.get("/app")
        .acting_as(&member)
        .await
        .assert_redirect_to("/two-factor/setup");
    Ok(())
}
