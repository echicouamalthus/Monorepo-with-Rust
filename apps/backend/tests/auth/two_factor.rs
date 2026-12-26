//! LIV-3 : la double authentification (S02, S06, M61, M62, D-117) et le mot de passe oublié (S03).

use app::modules::auth::mail::Notice;
use app::modules::auth::two_factor::{self, PENDING_LOGIN_KEY, TRUSTED_COOKIE};
use app::modules::auth::{Role, TwoFactorSecret, User};
use app::testing::{InertiaVisit, assert_module_page};
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::Value;
use totp_rs::{Builder, Secret};

/// Le code que l'application d'authentification affiche maintenant.
fn current_code(base32: &str) -> String {
    Builder::new()
        .with_secret(Secret::try_from_base32(base32).expect("un secret Base32"))
        .build()
        .expect("un TOTP")
        .generate_current()
        .to_string()
}

/// Active la 2FA d'un compte comme M61 l'aurait fait ; renvoie le secret et les codes de secours.
async fn enable(user: &User) -> laravel::Result<(String, Vec<String>)> {
    let base32 = Secret::generate().to_base32();
    create!(TwoFactorSecret {
        user_id: user.id,
        secret_encrypted: base32.as_str(),
        confirmed_at: Some(laravel::now().timestamp()),
        last_used_step: None::<i64>,
    })
    .await?;
    let codes = two_factor::regenerate_recovery_codes(user).await?;
    Ok((base32, codes))
}

fn pending(user: &User) -> Value {
    json!({ "two_factor_login": { "user_id": user.id, "remember": false, "at": laravel::now().timestamp().as_second() } })
}

#[laravel::test]
async fn with_two_factor_the_password_alone_does_not_open_the_session(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    enable(&member).await?;

    let response = app
        .post("/login")
        .from("/login")
        .form([("email", member.email.as_str()), ("password", "password")])
        .await;
    response
        .assert_redirect_to("/two-factor-challenge")
        .assert_session_present(PENDING_LOGIN_KEY)
        .assert_guest();

    let page = app
        .get("/two-factor-challenge")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "auth/two_factor_challenge");
    Ok(())
}

#[laravel::test]
async fn the_challenge_page_needs_a_password_checked_just_before(app: Application) {
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_valid_code_opens_the_session_once(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let (base32, _) = enable(&member).await?;
    let code = current_code(&base32);

    app.post("/two-factor-challenge")
        .with_session(pending(&member))
        .from("/two-factor-challenge")
        .form([("code", "000000")])
        .await
        .assert_redirect_back_with_errors(&["code"])
        .assert_invalid_messages(&[("code", "auth.two_factor.invalid_code")]);

    app.post("/two-factor-challenge")
        .with_session(pending(&member))
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/app")
        .assert_authenticated_as(&member)
        .assert_session_missing(PENDING_LOGIN_KEY)
        .assert_cookie_missing(TRUSTED_COOKIE);

    // Le même code ne sert pas deux fois (RFC 6238 §5.2).
    app.post("/two-factor-challenge")
        .with_session(pending(&member))
        .from("/two-factor-challenge")
        .form([("code", code.as_str())])
        .await
        .assert_redirect_back_with_errors(&["code"]);
    Ok(())
}

#[laravel::test]
async fn a_recovery_code_works_once_and_is_case_insensitive(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let (_, codes) = enable(&member).await?;
    let typed = codes[0].replace('-', "").to_lowercase();

    app.post("/two-factor-challenge")
        .with_session(pending(&member))
        .form([("code", typed.as_str()), ("recovery", "1")])
        .await
        .assert_redirect_to("/app")
        .assert_authenticated_as(&member);
    assert_eq!(two_factor::remaining_recovery_codes(&member).await?, 9);

    app.post("/two-factor-challenge")
        .with_session(pending(&member))
        .from("/two-factor-challenge")
        .form([("code", codes[0].as_str()), ("recovery", "1")])
        .await
        .assert_redirect_back_with_errors(&["code"])
        .assert_invalid_messages(&[("code", "auth.two_factor.invalid_recovery")]);
    Ok(())
}

#[laravel::test]
async fn a_trusted_device_skips_the_challenge_for_30_days(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let (base32, _) = enable(&member).await?;

    let verified = app
        .post("/two-factor-challenge")
        .with_session(pending(&member))
        .form([("code", current_code(&base32).as_str()), ("trust", "1")])
        .await;
    verified
        .assert_redirect_to("/app")
        .assert_cookie_present(TRUSTED_COOKIE);
    let trusted = verified.cookie(TRUSTED_COOKIE).expect("le cookie de confiance");

    app.post("/login")
        .cookie(TRUSTED_COOKIE, &trusted)
        .form([("email", member.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/app")
        .assert_authenticated_as(&member);

    // Un cookie forgé pour un autre compte ne vaut rien.
    let forged = trusted.replacen(&member.id.to_string(), "999999", 1);
    app.post("/login")
        .cookie(TRUSTED_COOKIE, &forged)
        .form([("email", member.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/two-factor-challenge");
    Ok(())
}

#[laravel::test]
async fn a_role_that_requires_two_factor_sends_its_members_to_the_setup(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let mut role = Role::first_where(Role::name.eq(Role::MEMBER)).await?.expect("le rôle");
    update!(role {
        requires_two_factor: true
    })
    .await?;

    app.get("/app")
        .acting_as(&member)
        .await
        .assert_redirect_to("/two-factor/setup");
    let page = app
        .get("/two-factor/setup")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "auth/two_factor_setup");
    page.has("setup.qr_svg").has("setup.secret");

    let secret = two_factor::secret_of(&member).await?.expect("un secret en attente");
    let code = current_code(&secret.secret_encrypted);
    app.post("/two-factor/confirmation")
        .acting_as(&member)
        .from("/two-factor/setup")
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/two-factor/setup")
        .assert_session_where("recovery_codes", |codes: Vec<String>| codes.len() == 10);
    assert!(two_factor::is_enabled(&member).await?);
    app.get("/app").acting_as(&member).await.assert_ok();

    // M62 : la 2FA exigée par le rôle ne se désactive pas.
    app.delete("/two-factor")
        .acting_as(&member)
        .form([("password", "password")])
        .await
        .assert_forbidden();
    assert!(two_factor::is_enabled(&member).await?);
    Ok(())
}

#[laravel::test]
async fn m62_regenerates_codes_and_disables_after_the_password(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let (_, old_codes) = enable(&member).await?;

    app.post("/two-factor/recovery-codes")
        .acting_as(&member)
        .from("/account")
        .form([("password", "faux")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    app.post("/two-factor/recovery-codes")
        .acting_as(&member)
        .from("/account")
        .form([("password", "password")])
        .await
        .assert_redirect_to("/account")
        .assert_session_where("recovery_codes", move |codes: Vec<String>| {
            codes.len() == 10 && !codes.contains(&old_codes[0])
        });

    app.delete("/two-factor")
        .acting_as(&member)
        .from("/account")
        .form([("password", "password")])
        .await
        .assert_redirect_to("/account")
        .assert_session_has("status", "auth.two_factor.disabled");
    assert!(!two_factor::is_enabled(&member).await?);
    assert_eq!(two_factor::remaining_recovery_codes(&member).await?, 0);
    Ok(())
}

#[laravel::test]
async fn forgot_password_answers_the_same_and_mails_only_active_accounts(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let member = User::factory()
        .named("Awa", "Mensah")
        .with_role(Role::MEMBER, &[])
        .create()
        .await?;

    app.post("/forgot-password")
        .form([("email", "personne@example.com")])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("forgot_sent", "personne@example.com");
    assert!(mail.queued::<Notice>().is_empty());

    app.post("/forgot-password")
        .form([("email", member.email.to_uppercase().as_str())])
        .await
        .assert_redirect_to("/forgot-password");
    let queued = mail.queued::<Notice>();
    assert_eq!(queued.len(), 1);
    let notice = queued[0].mailable();
    assert_eq!(notice.kind, "forgotten_password");
    assert!(
        notice
            .button
            .as_ref()
            .expect("un bouton")
            .url
            .contains("/reset-password/")
    );

    let page = app
        .get("/forgot-password")
        .with_session(json!({ "forgot_sent": "awa@example.com" }))
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "auth/forgot_password");
    page.equals("sent.masked", json!("a…@example.com"));
    Ok(())
}

#[laravel::test]
async fn a_reset_link_still_asks_for_the_code(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    enable(&member).await?;

    app.post("/forgot-password")
        .form([("email", member.email.as_str())])
        .await;
    let url = mail.queued::<Notice>()[0]
        .mailable()
        .button
        .as_ref()
        .expect("un bouton")
        .url
        .clone();
    let token = url
        .split("/reset-password/")
        .nth(1)
        .and_then(|path| path.split('?').next())
        .expect("le jeton")
        .to_owned();

    app.post("/reset-password")
        .inertia(json!({
            "token": token, "email": member.email,
            "password": "un-mot-de-passe-long", "password_confirmation": "un-mot-de-passe-long"
        }))
        .await
        .assert_redirect_to("/two-factor-challenge")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn m63_changes_the_password_after_the_current_one(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    app.put("/account/password")
        .acting_as(&member)
        .from("/account")
        .form([
            ("current_password", "faux"),
            ("password", "un-mot-de-passe-long"),
            ("password_confirmation", "un-mot-de-passe-long"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.put("/account/password")
        .acting_as(&member)
        .from("/account")
        .form([
            ("current_password", "password"),
            ("password", "un-mot-de-passe-long"),
            ("password_confirmation", "un-mot-de-passe-long"),
        ])
        .await
        .assert_redirect_to("/account")
        .assert_session_has("status", "auth.password.updated");

    app.post("/login")
        .form([("email", member.email.as_str()), ("password", "un-mot-de-passe-long")])
        .await
        .assert_redirect_to("/app");
    Ok(())
}

#[laravel::test]
async fn the_trusted_value_expires_and_follows_the_secret(_app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let (_, _) = enable(&member).await?;
    let secret = two_factor::secret_of(&member).await?.expect("le secret");
    let value = two_factor::trusted_value(member.id, &secret);
    assert!(two_factor::is_trusted(Some(&value), member.id, &secret));

    let expired = {
        let mut parts: Vec<&str> = value.split('.').collect();
        parts[1] = "1";
        parts.join(".")
    };
    assert!(!two_factor::is_trusted(Some(&expired), member.id, &secret));

    two_factor::disable(&member).await?;
    let (_, _) = enable(&member).await?;
    let renewed = two_factor::secret_of(&member).await?.expect("le nouveau secret");
    assert!(!two_factor::is_trusted(Some(&value), member.id, &renewed));
    Ok(())
}
