//! La langue (T1-03, D-035, D-036) : cookie `locale`, props partagées `locale` et `locales`,
//! et des clés de traduction à la place des phrases.

use app::modules::auth::User;
use app::testing::InertiaVisit;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_locale_is_french_by_default_and_follows_the_cookie(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("locale", json!("fr"))
        .equals(
            "locales",
            json!([{ "value": "fr", "label": "FR" }, { "value": "en", "label": "EN" }]),
        );
    app.get("/")
        .cookie("locale", "en")
        .await
        .assert_inertia()
        .equals("locale", json!("en"));
    app.get("/")
        .cookie("locale", "de")
        .await
        .assert_inertia()
        .equals("locale", json!("fr"));
}

#[laravel::test]
async fn a_guest_can_choose_the_language_from_the_login_page(app: Application) {
    app.put("/preferences/locale")
        .from("/login")
        .form([("locale", "en")])
        .await
        .assert_redirect_to("/login")
        .assert_cookie("locale", "en");
    app.put("/preferences/locale")
        .from("/login")
        .form([("locale", "de")])
        .await
        .assert_redirect_back_with_errors(&["locale"]);
}

#[laravel::test]
async fn the_server_sends_keys_not_sentences(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;

    app.get("/").await.assert_inertia().equals(
        "features.0",
        json!({
            "icon": "users",
            "title": "core.site.features.accounts.title",
            "text": "core.site.features.accounts.text",
        }),
    );
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("navigation.bar.0.label", json!("users.nav.module"));
    app.post("/admin/users")
        .acting_as(&admin)
        .from("/admin/users")
        .inertia(json!({ "mode": "invite", "entries": [{ "email": "pas-un-email" }], "role_ids": [] }))
        .await
        .assert_invalid_messages(&[("entries.0.email", "core.validation.email")]);
    Ok(())
}
