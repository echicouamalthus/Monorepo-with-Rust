//! S60 « Mon profil » (D-087) : sa propre fiche sous `/account`, sans droit particulier.

use app::modules::auth::{Role, SessionRecord, User};
use app::testing::{InertiaVisit, assert_module_page};
use laravel::model::{create, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

/// Une autre session du compte : la table exige un `payload`, que `SessionRecord` ne lit pas.
#[model(table = "sessions")]
struct OtherSession {
    id: String,
    user_id: Option<u64>,
    ip_address: Option<String>,
    user_agent: Option<String>,
    payload: String,
    last_activity: Timestamp,
}

#[laravel::test]
async fn every_account_opens_its_own_profile(app: Application) -> laravel::Result<()> {
    let member = User::factory()
        .named("Awa", "Mensah")
        .with_role(Role::MEMBER, &[])
        .create()
        .await?;

    let page = app
        .get("/account")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "users/users/show");
    page.equals("file.account", json!(true))
        .equals("file.base_url", json!("/account"))
        .equals("file.can.update", json!(true))
        .equals("file.can.suspend", json!(false))
        .equals("file.can.assign_roles", json!(false))
        .equals("file.mfa_enabled", json!(false))
        .equals("file.tabs.1.label", json!("users.file.tab_my_permissions"))
        .equals("file.tabs.1.href", json!("/account/roles"))
        .has_count("file.tabs", 5);

    for tab in ["roles", "teams", "sessions", "activity"] {
        app.get(format!("/account/{tab}")).acting_as(&member).await.assert_ok();
    }
    Ok(())
}

#[laravel::test]
async fn the_profile_changes_only_what_the_account_may_change(app: Application) -> laravel::Result<()> {
    let member = User::factory()
        .named("Awa", "Mensah")
        .with_role(Role::MEMBER, &[])
        .create()
        .await?;
    let email = member.email.clone();

    app.put("/account")
        .acting_as(&member)
        .from("/account")
        .inertia(json!({
            "first_name": "Awa", "last_name": "Mensah-Koné", "phone": "+225 07 08 09 10 11",
            "locale": "en", "timezone": "Africa/Abidjan", "email": "autre@example.com"
        }))
        .await
        .assert_redirect_to("/account")
        .assert_session_has("status", "users.account_page.saved");

    let member = User::find_or_fail(member.id).await?;
    assert_eq!(member.name, "Awa Mensah-Koné");
    assert_eq!(member.phone.as_deref(), Some("+2250708091011"));
    assert_eq!(member.locale.as_deref(), Some("en"));
    assert_eq!(member.email, email);
    Ok(())
}

#[laravel::test]
async fn signing_out_the_other_sessions_keeps_this_one(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    create!(OtherSession {
        id: "autre-appareil",
        user_id: Some(member.id),
        ip_address: Some("41.202.8.77"),
        user_agent: Some("Mozilla/5.0 (iPhone)"),
        payload: "",
        last_activity: laravel::now().timestamp(),
    })
    .await?;

    app.post("/account/sign-outs")
        .acting_as(&member)
        .from("/account/sessions")
        .await
        .assert_redirect_to("/account/sessions");
    assert!(SessionRecord::find("autre-appareil".to_owned()).await?.is_none());
    app.get("/account").acting_as(&member).await.assert_ok();
    Ok(())
}
