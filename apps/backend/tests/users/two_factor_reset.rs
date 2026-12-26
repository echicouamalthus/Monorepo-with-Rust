//! M64 et la case de M23 : réinitialiser la double authentification d'un compte (D-121).

use app::modules::audit::AuditLogEntry;
use app::modules::auth::two_factor;
use app::modules::auth::{ApiToken, TwoFactorSecret, User};
use app::testing::InertiaVisit;
use laravel::model::create;
use laravel::testing::prelude::*;
use totp_rs::Secret;

const RESETTER: &[&str] = &["admin.access", "users.view", "users.reset_two_factor"];
const PASSWORDS: &[&str] = &["admin.access", "users.view", "users.reset_password"];
const BOTH: &[&str] = &[
    "admin.access",
    "users.view",
    "users.reset_password",
    "users.reset_two_factor",
];

/// Active la 2FA d'un compte comme M61 l'aurait fait.
async fn enable(user: &User) -> laravel::Result<()> {
    let base32 = Secret::generate().to_base32();
    create!(TwoFactorSecret {
        user_id: user.id,
        secret_encrypted: base32.as_str(),
        confirmed_at: Some(laravel::now().timestamp()),
        last_used_step: None::<i64>,
    })
    .await?;
    two_factor::regenerate_recovery_codes(user).await?;
    Ok(())
}

async fn token_for(user: &User) -> laravel::Result<ApiToken> {
    create!(ApiToken {
        user_id: user.id,
        name: "iPhone",
        token_hash: ApiToken::hash(&ApiToken::generate_plain()),
        device: Some("iPhone 15"),
        created_at: laravel::now(),
        updated_at: laravel::now(),
    })
    .await
}

async fn tokens_of(user: &User) -> laravel::Result<u64> {
    ApiToken::query().filter(ApiToken::user_id.eq(user.id)).count().await
}

async fn reset_logged(user: &User) -> laravel::Result<bool> {
    Ok(AuditLogEntry::query()
        .filter(AuditLogEntry::target_id.eq(user.id))
        .get()
        .await?
        .iter()
        .any(|entry| entry.code == "user.two_factor_reset"))
}

#[laravel::test]
async fn resetting_two_factor_clears_the_secret_and_can_sign_out(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("support", RESETTER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    enable(&kofi).await?;
    token_for(&kofi).await?;
    let url = format!("/admin/users/{}", kofi.id);

    app.get(&url)
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("file.can.reset_two_factor", json!(true))
        .equals("file.mfa_enabled", json!(true));

    app.post(format!("{url}/two-factor-reset"))
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "sign_out": true }))
        .await
        .assert_redirect_to(&url)
        .assert_session_has("status", "users.two_factor_reset.done_signed_out?name=Kofi&count=1");

    assert!(!two_factor::is_enabled(&kofi).await?);
    assert!(two_factor::secret_of(&kofi).await?.is_none());
    assert_eq!(two_factor::remaining_recovery_codes(&kofi).await?, 0);
    assert_eq!(tokens_of(&kofi).await?, 0);
    assert!(reset_logged(&kofi).await?);

    // Déjà réinitialisée : plus rien à effacer.
    app.post(format!("{url}/two-factor-reset"))
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "sign_out": false }))
        .await
        .assert_redirect_back_with_errors(&["user"]);
    Ok(())
}

#[laravel::test]
async fn keeping_the_sessions_leaves_tokens_alone(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("support", RESETTER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    enable(&kofi).await?;
    token_for(&kofi).await?;
    let url = format!("/admin/users/{}", kofi.id);

    app.post(format!("{url}/two-factor-reset"))
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "sign_out": false }))
        .await
        .assert_redirect_to(&url)
        .assert_session_has("status", "users.two_factor_reset.done?name=Kofi&count=0");
    assert!(!two_factor::is_enabled(&kofi).await?);
    assert_eq!(tokens_of(&kofi).await?, 1);
    Ok(())
}

#[laravel::test]
async fn two_factor_reset_is_refused_without_the_right_on_self_and_on_super_admins(
    app: Application,
) -> laravel::Result<()> {
    let manager = User::factory().with_role("support", RESETTER).create().await?;
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    let boss = User::factory().super_admin().create().await?;
    let other_boss = User::factory().super_admin().create().await?;
    let kofi = User::factory().create().await?;
    for user in [&manager, &boss, &other_boss, &kofi] {
        enable(user).await?;
    }
    let body = json!({ "sign_out": false });

    for (actor, target) in [(&viewer, &kofi), (&manager, &manager), (&manager, &boss)] {
        app.post(format!("/admin/users/{}/two-factor-reset", target.id))
            .acting_as(actor)
            .inertia(body.clone())
            .await
            .assert_forbidden();
    }
    assert!(two_factor::is_enabled(&manager).await?);
    assert!(two_factor::is_enabled(&boss).await?);

    app.get(format!("/admin/users/{}", boss.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("file.can.reset_two_factor", json!(false));

    // Un super-admin peut réinitialiser celle d'un autre super-admin.
    let url = format!("/admin/users/{}", other_boss.id);
    app.post(format!("{url}/two-factor-reset"))
        .acting_as(&boss)
        .from(&url)
        .inertia(body)
        .await
        .assert_redirect_to(&url);
    assert!(!two_factor::is_enabled(&other_boss).await?);
    Ok(())
}

#[laravel::test]
async fn the_password_reset_can_also_reset_two_factor(app: Application) -> laravel::Result<()> {
    let helpdesk = User::factory().with_role("helpdesk", PASSWORDS).create().await?;
    let support = User::factory().with_role("support", BOTH).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    enable(&kofi).await?;
    let url = format!("/admin/users/{}", kofi.id);
    let reset = format!("{url}/password-reset");
    let body = json!({ "method": "temporary", "sign_out": false, "reset_two_factor": true });

    // Sans le droit, rien n'est fait, pas même le mot de passe.
    app.post(&reset)
        .acting_as(&helpdesk)
        .from(&url)
        .inertia(body.clone())
        .await
        .assert_forbidden();
    assert!(!User::find_or_fail(kofi.id).await?.must_change_password);
    assert!(two_factor::is_enabled(&kofi).await?);

    app.post(&reset)
        .acting_as(&support)
        .from(&url)
        .inertia(body)
        .await
        .assert_redirect_to(&url)
        .assert_session_has("status", "users.password_reset.temporary_done_mfa?name=Kofi%20Diallo");
    assert!(User::find_or_fail(kofi.id).await?.must_change_password);
    assert!(!two_factor::is_enabled(&kofi).await?);
    assert!(reset_logged(&kofi).await?);
    Ok(())
}
