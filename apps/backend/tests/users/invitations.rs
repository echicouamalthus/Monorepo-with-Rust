use app::modules::auth::{Role, User, UserStatus};
use app::modules::users::actions::expire_invitations;
use app::modules::users::mail::Notice;
use app::modules::users::models::{Invitation, InvitationStatus};
use app::testing::{InertiaVisit, assert_module_page};
use laravel::mail;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

const INVITER: &[&str] = &["admin.access", "users.view", "users.invite"];

/// Le jeton en clair, lu dans le bouton du dernier e-mail d'invitation.
fn token_of(mail: &mail::MailFake) -> String {
    let queued = mail.queued::<Notice>();
    let notice = queued.last().expect("un e-mail").mailable();
    assert_eq!(notice.kind, "invitation");
    let url = &notice.button.as_ref().expect("un bouton").url;
    url.rsplit("/invitations/").next().expect("le jeton").to_owned()
}

async fn invite(app: &Application, actor: &User, email: &str) {
    app.post("/admin/users")
        .acting_as(actor)
        .from("/admin/users")
        .inertia(json!({ "mode": "invite", "entries": [{ "email": email }], "role_ids": [] }))
        .await
        .assert_redirect_to("/admin/users");
}

#[laravel::test]
async fn inviting_creates_invited_accounts_and_queues_one_email_each(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let manager = User::factory().with_role("manager", INVITER).create().await?;
    let member = Role::named(Role::MEMBER, "Membre", false).await?;

    app.post("/admin/users")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({
            "mode": "invite",
            "entries": [{ "email": "Aicha.Traore@Example.com" }, { "email": "yann@example.com", "phone": "+2250544211087" }],
            "role_ids": [member.id]
        }))
        .await
        .assert_redirect_to("/admin/users")
        .assert_session_has("status", "users.invite.sent?count=2");

    let aicha = User::first_where(User::email.eq("aicha.traore@example.com"))
        .await?
        .expect("invitée");
    assert_eq!(aicha.status, UserStatus::Invited);
    assert!(aicha.password.is_none());
    assert_eq!(
        (aicha.first_name.as_str(), aicha.last_name.as_str()),
        ("Aicha", "Traore")
    );
    assert_eq!(
        aicha
            .roles()
            .get()
            .await?
            .iter()
            .map(|role| role.id)
            .collect::<Vec<_>>(),
        [member.id]
    );
    let invitation = Invitation::pending_for(aicha.id).await?.expect("en attente");
    assert_eq!(invitation.invited_by, Some(manager.id));
    assert!(invitation.is_open());

    mail.assert_queued_times::<Notice>(2);
    mail.assert_queued_where::<Notice>(|email| {
        email.has_to("yann@example.com") && email.mailable().kind == "invitation"
    });
    Ok(())
}

#[laravel::test]
async fn creating_accounts_gives_temporary_passwords_and_sends_nothing(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let manager = User::factory().with_role("manager", INVITER).create().await?;

    app.post("/admin/users")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "mode": "create", "entries": [{ "email": "nina@example.com" }], "role_ids": [] }))
        .await
        .assert_redirect_to("/admin/users")
        .assert_session_has("status", "users.invite.created?count=1");

    let nina = User::first_where(User::email.eq("nina@example.com"))
        .await?
        .expect("créée");
    assert_eq!(nina.status, UserStatus::Active);
    assert!(nina.password.is_some());
    assert!(nina.must_change_password);
    assert!(Invitation::pending_for(nina.id).await?.is_none());
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn taken_duplicate_and_already_invited_addresses_are_refused(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let manager = User::factory().with_role("manager", INVITER).create().await?;
    let taken = User::factory().create().await?;
    invite(&app, &manager, "pending@example.com").await;

    app.post("/admin/users")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "mode": "invite", "entries": [{ "email": taken.email }], "role_ids": [] }))
        .await
        .assert_redirect_back_with_errors(&["entries.0.email"]);
    app.post("/admin/users")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "mode": "invite", "entries": [{ "email": "a@example.com" }, { "email": "A@example.com" }], "role_ids": [] }))
        .await
        .assert_redirect_back_with_errors(&["entries.1.email"]);
    app.post("/admin/users")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "mode": "invite", "entries": [{ "email": "pending@example.com" }], "role_ids": [] }))
        .await
        .assert_redirect_back_with_errors(&["entries.0.email"]);
    app.post("/admin/users")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "mode": "invite", "entries": [], "role_ids": [] }))
        .await
        .assert_redirect_back_with_errors(&["entries"]);
    Ok(())
}

#[laravel::test]
async fn a_viewer_cannot_open_the_invitations_tab(app: Application) -> laravel::Result<()> {
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    app.get("/admin/users/invitations")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_invitations_tab_lists_resends_and_revokes(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let manager = User::factory().with_role("manager", INVITER).create().await?;
    invite(&app, &manager, "zoe@example.com").await;
    let zoe = User::first_where(User::email.eq("zoe@example.com"))
        .await?
        .expect("invitée");
    let first = Invitation::pending_for(zoe.id).await?.expect("en attente");

    let page = app
        .get("/admin/users/invitations")
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "users/invitations/index");
    page.has_count("invitations.data", 1)
        .equals("invitations.data.0.email", json!("zoe@example.com"))
        .equals("invitations.data.0.can_resend", json!(true))
        .equals("counts.pending", json!(1))
        .equals("status", json!("open"));

    app.post(format!("/admin/users/invitations/{}/renewal", first.id))
        .acting_as(&manager)
        .from("/admin/users/invitations")
        .await
        .assert_redirect_to("/admin/users/invitations");
    let first = Invitation::find(first.id).await?.expect("gardée");
    assert_eq!(first.status, InvitationStatus::Revoked);
    let second = Invitation::pending_for(zoe.id).await?.expect("une nouvelle");
    assert_ne!(second.id, first.id);
    mail.assert_queued_times::<Notice>(2);

    app.delete(format!("/admin/users/invitations/{}", second.id))
        .acting_as(&manager)
        .from("/admin/users/invitations")
        .await
        .assert_redirect_to("/admin/users/invitations");
    let second = Invitation::find(second.id).await?.expect("gardée");
    assert_eq!(second.status, InvitationStatus::Revoked);
    assert_eq!(
        User::find(zoe.id).await?.expect("jamais supprimé").status,
        UserStatus::Invited
    );
    Ok(())
}

#[laravel::test]
async fn the_invited_person_accepts_and_arrives_logged_in(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let manager = User::factory().with_role("manager", INVITER).create().await?;
    invite(&app, &manager, "awa.diallo@example.com").await;
    let token = token_of(&mail);

    let page = app
        .get(format!("/invitations/{token}"))
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "users/invitations/accept");
    page.equals("email", json!("awa.diallo@example.com"))
        .equals("first_name", json!("Awa"));

    app.post(format!("/invitations/{token}"))
        .inertia(json!({
            "first_name": "Awa", "last_name": "Diallo",
            "password": "un-mot-de-passe-long", "password_confirmation": "un-mot-de-passe-long"
        }))
        .await
        .assert_redirect_to("/app");

    let awa = User::first_where(User::email.eq("awa.diallo@example.com"))
        .await?
        .expect("activée");
    assert_eq!(awa.status, UserStatus::Active);
    assert!(!awa.must_change_password);
    assert!(awa.email_verified_at.is_some());

    let page = app
        .get(format!("/invitations/{token}"))
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "users/invitations/invalid");
    page.equals("reason", json!("users.invitation.invalid_accepted"));
    Ok(())
}

#[laravel::test]
async fn a_short_password_or_an_unknown_link_is_refused(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let manager = User::factory().with_role("manager", INVITER).create().await?;
    invite(&app, &manager, "kofi@example.com").await;
    let token = token_of(&mail);

    app.post(format!("/invitations/{token}"))
        .from(&format!("/invitations/{token}"))
        .inertia(
            json!({ "first_name": "Kofi", "last_name": "", "password": "court", "password_confirmation": "autre" }),
        )
        .await
        .assert_redirect_back_with_errors(&["last_name", "password"]);

    app.get("/invitations/inconnu")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("reason", json!("users.invitation.invalid_unknown"));
    Ok(())
}

#[laravel::test]
async fn overdue_invitations_expire(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let manager = User::factory().with_role("manager", INVITER).create().await?;
    invite(&app, &manager, "late@example.com").await;
    let token = token_of(&mail);
    let late = User::first_where(User::email.eq("late@example.com"))
        .await?
        .expect("invitée");
    let invitation = Invitation::pending_for(late.id).await?.expect("en attente");
    Invitation::query()
        .filter(Invitation::id.eq(invitation.id))
        .update()
        .expires_at(laravel::now().minus(1.hours()).timestamp())
        .await?;

    assert_eq!(expire_invitations::handle().await?, 1);
    let invitation = Invitation::find(invitation.id).await?.expect("gardée");
    assert_eq!(invitation.status, InvitationStatus::Expired);
    app.get(format!("/invitations/{token}"))
        .await
        .assert_inertia()
        .equals("reason", json!("users.invitation.invalid_expired"));
    Ok(())
}
