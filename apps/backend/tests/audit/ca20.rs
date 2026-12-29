//! CA-20 (RG-18, 02 §5.2) : chaque route qui modifie écrit exactement une entrée d'audit dont
//! le code est dans la liste fermée (05 §5.1). Les lectures tracées pour la sécurité
//! (`auth.login`, `auth.login_failed`, `auth.recovery_code_used`) ne comptent pas.
//!
//! [`ROUTES`] liste toutes les routes non-GET : une nouvelle route fait échouer
//! `every_mutating_route_is_listed` tant qu'elle n'y est pas, auditée ou exemptée avec sa raison.

use std::collections::BTreeSet;

use app::modules::audit::AuditLogEntry;
use app::modules::auth::mail::Notice as AuthNotice;
use app::modules::auth::{Role, TwoFactorSecret, User};
use app::modules::blog::models::{Author, Category, Post, Tag};
use app::modules::rbac::models::AccessRequest;
use app::modules::settings::{ReferenceList, ReferenceValue};
use app::modules::teams::models::Team;
use app::modules::users::mail::Notice;
use app::modules::users::models::Invitation;
use app::testing::InertiaVisit;
use laravel::db::{self, values};
use laravel::http::client::Attachment;
use laravel::mail;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use totp_rs::{Builder, Secret};

/// Ce qu'une route doit écrire au journal.
enum Expect {
    Audited,
    Exempt(&'static str),
}

use Expect::{Audited, Exempt};

/// Toutes les routes qui ne sont pas des lectures, comme `route:list` les écrit.
const ROUTES: &[(&str, &str, Expect)] = &[
    (
        "POST",
        "/_workflow/resume",
        Exempt("route interne du framework (workflows), aucune donnée métier"),
    ),
    (
        "PUT",
        "/preferences/locale",
        Exempt("préférence d'affichage en cookie, rien en base"),
    ),
    (
        "PUT",
        "/preferences/theme",
        Exempt("préférence d'affichage en cookie, rien en base"),
    ),
    (
        "POST",
        "/login",
        Exempt("connexion : lecture tracée auth.login, hors CA-20 (05 §5.1)"),
    ),
    (
        "POST",
        "/two-factor-challenge",
        Exempt("connexion : lecture tracée, hors CA-20 (05 §5.1)"),
    ),
    (
        "POST",
        "/api/auth/login",
        Exempt("connexion : lecture tracée, hors CA-20 (05 §5.1)"),
    ),
    (
        "POST",
        "/admin/users/imports/preview",
        Exempt("aperçu : lit le fichier, n'écrit rien"),
    ),
    (
        "POST",
        "/two-factor",
        Exempt("secret en attente ; l'activation est tracée à la confirmation"),
    ),
    (
        "POST",
        "/admin/blog/images",
        Exempt("fichier seul, aucune ligne en base ; l'article est tracé"),
    ),
    ("POST", "/forgot-password", Audited),
    ("POST", "/reset-password", Audited),
    ("POST", "/logout", Audited),
    ("PUT", "/password/change", Audited),
    ("DELETE", "/two-factor", Audited),
    ("POST", "/two-factor/confirmation", Audited),
    ("POST", "/two-factor/recovery-codes", Audited),
    ("PUT", "/account/password", Audited),
    ("POST", "/api/auth/logout", Audited),
    ("POST", "/invitations/{token}", Audited),
    ("DELETE", "/admin/users/invitations/{invitation}", Audited),
    ("POST", "/admin/users/invitations/{invitation}/renewal", Audited),
    ("POST", "/admin/users/imports", Audited),
    ("POST", "/admin/users/bulk/roles", Audited),
    ("POST", "/admin/users/bulk/suspensions", Audited),
    ("POST", "/admin/users/bulk/deactivations", Audited),
    ("POST", "/admin/users/bulk/teams", Audited),
    ("POST", "/admin/users", Audited),
    ("PUT", "/admin/users/{user}", Audited),
    ("POST", "/admin/users/{user}/roles", Audited),
    ("DELETE", "/admin/users/{user}/roles/{role}", Audited),
    ("POST", "/admin/users/{user}/avatar", Audited),
    ("DELETE", "/admin/users/{user}/avatar", Audited),
    ("POST", "/admin/users/{user}/teams", Audited),
    ("DELETE", "/admin/users/{user}/sessions/{session_record}", Audited),
    ("POST", "/admin/users/{user}/sign-outs", Audited),
    ("POST", "/admin/users/{user}/suspension", Audited),
    ("POST", "/admin/users/{user}/reactivation", Audited),
    ("POST", "/admin/users/{user}/password-reset", Audited),
    ("POST", "/admin/users/{user}/two-factor-reset", Audited),
    ("POST", "/admin/users/{user}/impersonate", Audited),
    ("DELETE", "/impersonation", Audited),
    ("PUT", "/account", Audited),
    ("DELETE", "/account/sessions/{session_record}", Audited),
    ("POST", "/account/sign-outs", Audited),
    ("POST", "/account/avatar", Audited),
    ("DELETE", "/account/avatar", Audited),
    ("POST", "/admin/teams", Audited),
    ("PUT", "/admin/teams/{team}", Audited),
    ("DELETE", "/admin/teams/{team}", Audited),
    ("POST", "/admin/teams/{team}/members", Audited),
    ("DELETE", "/admin/teams/{team}/members/{user}", Audited),
    ("POST", "/access-requests", Audited),
    ("POST", "/admin/roles", Audited),
    ("PUT", "/admin/roles/{role}", Audited),
    ("DELETE", "/admin/roles/{role}", Audited),
    ("POST", "/admin/roles/{role}/duplicates", Audited),
    ("POST", "/admin/roles/access-requests/{access_request}/grants", Audited),
    (
        "POST",
        "/admin/roles/access-requests/{access_request}/refusals",
        Audited,
    ),
    ("POST", "/admin/blog/posts", Audited),
    ("PUT", "/admin/blog/posts/{post}", Audited),
    ("DELETE", "/admin/blog/posts/{post}", Audited),
    ("POST", "/admin/blog/posts/{post}/publication", Audited),
    ("DELETE", "/admin/blog/posts/{post}/publication", Audited),
    ("POST", "/admin/blog/categories", Audited),
    ("DELETE", "/admin/blog/categories/{category}", Audited),
    ("POST", "/admin/blog/tags", Audited),
    ("DELETE", "/admin/blog/tags/{tag}", Audited),
    ("POST", "/admin/blog/authors", Audited),
    ("PUT", "/admin/blog/authors/{author}", Audited),
    ("DELETE", "/admin/blog/authors/{author}", Audited),
];

/// Les entrées de sécurité qui ne sont pas des mutations (05 §5.1, notes).
const READS: [&str; 3] = ["auth.login", "auth.login_failed", "auth.recovery_code_used"];

/// Les routes de l'application qui ne sont pas des lectures, sauf les deux 404.
fn mutating_routes(app: &Application) -> BTreeSet<(String, String)> {
    app.routes()
        .iter()
        .filter(|route| !route.uri.contains("{fallback}"))
        .flat_map(|route| {
            route
                .methods
                .iter()
                .filter(|method| !["GET", "HEAD", "PATCH"].contains(&method.as_str()))
                .map(|method| (method.clone(), route.uri.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[laravel::test]
async fn every_mutating_route_is_listed(app: Application) {
    let listed: BTreeSet<(String, String)> = ROUTES
        .iter()
        .map(|(method, uri, _)| ((*method).to_owned(), (*uri).to_owned()))
        .collect();
    let actual = mutating_routes(&app);
    let missing: Vec<_> = actual.difference(&listed).collect();
    let stale: Vec<_> = listed.difference(&actual).collect();
    for (method, uri, expect) in ROUTES {
        if let Exempt(reason) = expect {
            assert!(!reason.is_empty(), "{method} {uri} : exemption sans raison");
        }
    }
    assert!(
        missing.is_empty(),
        "routes à ajouter à ROUTES (auditée ou exemptée) : {missing:?}"
    );
    assert!(stale.is_empty(), "routes de ROUTES qui n'existent plus : {stale:?}");
}

#[test]
fn the_closed_list_has_no_duplicate() {
    let codes = app::modules::audit_codes();
    let unique: BTreeSet<&str> = codes.iter().copied().collect();
    assert_eq!(unique.len(), codes.len());
    assert!(codes.iter().all(|code| code.split('.').count() == 2), "{codes:?}");
}

/// Le journal d'un appel : les routes vérifiées, et le dernier id vu.
struct Harness {
    covered: BTreeSet<String>,
    failures: Vec<String>,
    seen: u64,
}

impl Harness {
    async fn new() -> laravel::Result<Self> {
        Ok(Self {
            covered: BTreeSet::new(),
            failures: Vec::new(),
            seen: last_id().await?,
        })
    }

    /// Vérifie que l'appel `route` a réussi et écrit `expected` entrées de la liste fermée.
    async fn check(&mut self, route: &str, expected: usize, response: TestResponse) -> laravel::Result<()> {
        assert!(
            response.status().as_u16() < 400,
            "{route} : réponse {}\n{}",
            response.status(),
            response.text().chars().take(400).collect::<String>()
        );
        response.assert_valid(&[]);
        let entries = AuditLogEntry::query()
            .filter(AuditLogEntry::id.gt(self.seen))
            .get()
            .await?;
        self.seen = last_id().await?;
        let closed = app::modules::audit_codes();
        let codes: Vec<&str> = entries.iter().map(|entry| entry.code.as_str()).collect();
        for code in &codes {
            assert!(closed.contains(code), "{route} : code {code} hors de la liste fermée");
        }
        let mutations: Vec<&&str> = codes.iter().filter(|code| !READS.contains(code)).collect();
        if mutations.len() != expected {
            self.failures
                .push(format!("{route} : {expected} attendue(s), écrites {codes:?}"));
        }
        self.covered.insert(route.to_owned());
        Ok(())
    }

    /// Une préparation qui écrit au journal sans être vérifiée.
    async fn skip(&mut self) -> laravel::Result<()> {
        self.seen = last_id().await?;
        Ok(())
    }

    fn assert_complete(&self) {
        let audited: BTreeSet<String> = ROUTES
            .iter()
            .filter(|(_, _, expect)| matches!(expect, Audited))
            .map(|(method, uri, _)| format!("{method} {uri}"))
            .collect();
        let missing: Vec<_> = audited.difference(&self.covered).collect();
        assert!(missing.is_empty(), "routes auditées sans appel vérifié : {missing:?}");
        assert!(
            self.failures.is_empty(),
            "écarts au journal :\n{}",
            self.failures.join("\n")
        );
    }
}

async fn last_id() -> laravel::Result<u64> {
    Ok(AuditLogEntry::query()
        .order_by(AuditLogEntry::id.desc())
        .first()
        .await?
        .map_or(0, |entry| entry.id))
}

async fn reference(list: ReferenceList, code: &str) -> laravel::Result<ReferenceValue> {
    create!(ReferenceValue {
        list_code: list.code(),
        code: code,
        label_fr: format!("{code} fr"),
        label_en: format!("{code} en"),
        position: 1,
        active: true,
    })
    .await
}

async fn session(id: &str, user: &User) -> laravel::Result<()> {
    db::table("sessions")
        .insert(values! {
            id: id,
            user_id: user.id,
            payload: "",
            last_activity: laravel::now().timestamp(),
        })
        .await?;
    Ok(())
}

fn current_code(base32: &str) -> String {
    Builder::new()
        .with_secret(Secret::try_from_base32(base32).expect("un secret Base32"))
        .build()
        .expect("un TOTP")
        .generate_current()
        .to_string()
}

async fn enable_two_factor(user: &User) -> laravel::Result<()> {
    create!(TwoFactorSecret {
        user_id: user.id,
        secret_encrypted: Secret::generate().to_base32().as_str(),
        confirmed_at: Some(laravel::now().timestamp()),
        last_used_step: None::<i64>,
    })
    .await?;
    Ok(())
}

fn invitation_token() -> impl Fn(&mail::MailFake) -> String {
    |mail| {
        let sent = mail.sent::<Notice>();
        let notice = sent.last().expect("un e-mail").mailable();
        let url = &notice.button.as_ref().expect("un bouton").url;
        url.rsplit("/invitations/").next().expect("le jeton").to_owned()
    }
}

#[laravel::test]
async fn every_mutation_writes_exactly_one_entry_of_the_closed_list(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    storage::fake("public")?;
    let admin = User::factory().super_admin().create().await?;
    create!(Author::factory() { user_id: admin.id }).await?;
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let mut h = Harness::new().await?;

    Box::pin(users(&app, &mut h, &mail, &admin, &member)).await?;
    Box::pin(account(&app, &mut h, &mail, &admin, &member)).await?;
    Box::pin(teams(&app, &mut h, &mail, &admin, &member)).await?;
    Box::pin(rbac(&app, &mut h, &mail, &admin, &member)).await?;
    Box::pin(blog(&app, &mut h, &mail, &admin, &member)).await?;
    Box::pin(auth(&app, &mut h, &mail, &admin, &member)).await?;
    h.assert_complete();
    Ok(())
}

async fn users(
    app: &Application,
    h: &mut Harness,
    mail: &mail::MailFake,
    admin: &User,
    _member: &User,
) -> laravel::Result<()> {
    let suspension_reason = reference(ReferenceList::SuspensionReasons, "LONG_ABSENCE").await?;
    let departure_reason = reference(ReferenceList::DepartureReasons, "END_OF_CONTRACT").await?;
    let support = Role::named("support", "Support", false).await?;
    h.skip().await?;
    // ----- Users : invitations, import, actions groupées -----
    let invite = |email: &str| {
        app.post("/admin/users")
            .acting_as(admin)
            .from("/admin/users")
            .inertia(json!({ "mode": "invite", "entries": [{ "email": email }], "role_ids": [] }))
    };
    h.check("POST /admin/users", 1, invite("zoe@example.com").await).await?;
    let zoe = User::first_where(User::email.eq("zoe@example.com"))
        .await?
        .expect("invitée");
    let first = Invitation::pending_for(zoe.id).await?.expect("en attente");
    h.check(
        "POST /admin/users/invitations/{invitation}/renewal",
        1,
        app.post(format!("/admin/users/invitations/{}/renewal", first.id))
            .acting_as(admin)
            .from("/admin/users/invitations")
            .await,
    )
    .await?;
    let second = Invitation::pending_for(zoe.id).await?.expect("la nouvelle");
    h.check(
        "DELETE /admin/users/invitations/{invitation}",
        1,
        app.delete(format!("/admin/users/invitations/{}", second.id))
            .acting_as(admin)
            .from("/admin/users/invitations")
            .await,
    )
    .await?;

    invite("awa.diallo@example.com")
        .await
        .assert_redirect_to("/admin/users");
    h.skip().await?;
    let token = invitation_token()(mail);
    h.check(
        "POST /invitations/{token}",
        1,
        app.post(format!("/invitations/{token}"))
            .inertia(json!({
                "first_name": "Awa", "last_name": "Diallo",
                "password": "un-mot-de-passe-long", "password_confirmation": "un-mot-de-passe-long"
            }))
            .await,
    )
    .await?;

    // L'import écrit `user.imported` une fois, plus `user.invited` par compte (05 §5.1).
    h.check(
        "POST /admin/users/imports",
        3,
        app.post("/admin/users/imports")
            .acting_as(admin)
            .from("/admin/users")
            .attach(
                "file",
                Attachment::from_data(
                    b"prenom,nom,email\nAma,Kone,ama@exemple.com\nYao,Kouame,yao@exemple.com\n".to_vec(),
                    "utilisateurs.csv",
                ),
            )
            .form([("mode", "invite")])
            .await,
    )
    .await?;

    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let fatou = User::factory().named("Fatou", "Ndiaye").create().await?;
    let finance = create!(Team { name: "Finance" }).await?;
    h.skip().await?;
    h.check(
        "POST /admin/users/bulk/roles",
        1,
        app.post("/admin/users/bulk/roles")
            .acting_as(admin)
            .from("/admin/users")
            .inertia(json!({ "user_ids": [kofi.id], "role_id": support.id }))
            .await,
    )
    .await?;
    h.check(
        "POST /admin/users/bulk/teams",
        1,
        app.post("/admin/users/bulk/teams")
            .acting_as(admin)
            .from("/admin/users")
            .inertia(json!({ "user_ids": [kofi.id], "team_id": finance.id, "mode": "add" }))
            .await,
    )
    .await?;
    h.check(
        "POST /admin/users/bulk/suspensions",
        1,
        app.post("/admin/users/bulk/suspensions")
            .acting_as(admin)
            .from("/admin/users")
            .inertia(json!({
                "user_ids": [fatou.id], "reason_id": suspension_reason.id,
                "reactivation": "manual", "notify": false
            }))
            .await,
    )
    .await?;
    h.check(
        "POST /admin/users/bulk/deactivations",
        1,
        app.post("/admin/users/bulk/deactivations")
            .acting_as(admin)
            .from("/admin/users")
            .inertia(json!({ "user_ids": [fatou.id], "reason_id": departure_reason.id }))
            .await,
    )
    .await?;

    // ----- Users : la fiche -----
    let file = format!("/admin/users/{}", kofi.id);
    h.check(
        "PUT /admin/users/{user}",
        1,
        app.put(&file)
            .acting_as(admin)
            .from(&file)
            .inertia(json!({
                "first_name": "Kofi", "last_name": "Mensah", "email": kofi.email,
                "phone": null, "locale": "fr", "timezone": "Africa/Abidjan",
                "job_title_id": null, "site_id": null, "manager_id": null
            }))
            .await,
    )
    .await?;
    let accountant = Role::named("accountant", "Comptable", false).await?;
    h.check(
        "POST /admin/users/{user}/roles",
        1,
        app.post(format!("{file}/roles"))
            .acting_as(admin)
            .from(&file)
            .inertia(json!({ "role_ids": [accountant.id] }))
            .await,
    )
    .await?;
    h.check(
        "DELETE /admin/users/{user}/roles/{role}",
        1,
        app.delete(format!("{file}/roles/{}", accountant.id))
            .acting_as(admin)
            .from(&file)
            .await,
    )
    .await?;
    h.check(
        "POST /admin/users/{user}/avatar",
        1,
        app.post(format!("{file}/avatar"))
            .acting_as(admin)
            .from(&file)
            .attach("photo", Attachment::fake_image("kofi.png", 64, 64))
            .await,
    )
    .await?;
    h.check(
        "DELETE /admin/users/{user}/avatar",
        1,
        app.delete(format!("{file}/avatar")).acting_as(admin).from(&file).await,
    )
    .await?;
    let support_team = create!(Team { name: "Support" }).await?;
    h.skip().await?;
    h.check(
        "POST /admin/users/{user}/teams",
        1,
        app.post(format!("{file}/teams"))
            .acting_as(admin)
            .from(&file)
            .inertia(json!({ "team_id": support_team.id, "lead": false }))
            .await,
    )
    .await?;
    session("kofi-phone", &kofi).await?;
    h.check(
        "DELETE /admin/users/{user}/sessions/{session_record}",
        1,
        app.delete(format!("{file}/sessions/kofi-phone"))
            .acting_as(admin)
            .from(&file)
            .await,
    )
    .await?;
    session("kofi-laptop", &kofi).await?;
    h.check(
        "POST /admin/users/{user}/sign-outs",
        1,
        app.post(format!("{file}/sign-outs")).acting_as(admin).from(&file).await,
    )
    .await?;
    h.check(
        "POST /admin/users/{user}/suspension",
        1,
        app.post(format!("{file}/suspension"))
            .acting_as(admin)
            .from(&file)
            .inertia(json!({ "reason_id": suspension_reason.id, "reactivation": "manual" }))
            .await,
    )
    .await?;
    h.check(
        "POST /admin/users/{user}/reactivation",
        1,
        app.post(format!("{file}/reactivation"))
            .acting_as(admin)
            .from(&file)
            .await,
    )
    .await?;
    h.check(
        "POST /admin/users/{user}/password-reset",
        1,
        app.post(format!("{file}/password-reset"))
            .acting_as(admin)
            .from(&file)
            .inertia(json!({ "method": "link", "sign_out": false }))
            .await,
    )
    .await?;
    enable_two_factor(&kofi).await?;
    h.check(
        "POST /admin/users/{user}/two-factor-reset",
        1,
        app.post(format!("{file}/two-factor-reset"))
            .acting_as(admin)
            .from(&file)
            .inertia(json!({ "sign_out": false }))
            .await,
    )
    .await?;
    let started = app.post(format!("{file}/impersonate")).acting_as(admin).await;
    let home = app.get("/app").with_cookies_from(&started).await;
    h.check("POST /admin/users/{user}/impersonate", 1, started).await?;
    h.check(
        "DELETE /impersonation",
        1,
        app.delete("/impersonation").with_cookies_from(&home).await,
    )
    .await?;

    Ok(())
}

async fn account(
    app: &Application,
    h: &mut Harness,
    _mail: &mail::MailFake,
    _admin: &User,
    member: &User,
) -> laravel::Result<()> {
    // ----- Mon profil -----
    h.check(
        "PUT /account",
        1,
        app.put("/account")
            .acting_as(member)
            .from("/account")
            .inertia(json!({
                "first_name": "Awa", "last_name": "Mensah", "phone": null,
                "locale": "fr", "timezone": "Africa/Abidjan"
            }))
            .await,
    )
    .await?;
    session("member-tablet", member).await?;
    h.check(
        "DELETE /account/sessions/{session_record}",
        1,
        app.delete("/account/sessions/member-tablet")
            .acting_as(member)
            .from("/account")
            .await,
    )
    .await?;
    session("member-phone", member).await?;
    h.check(
        "POST /account/sign-outs",
        1,
        app.post("/account/sign-outs").acting_as(member).from("/account").await,
    )
    .await?;
    h.check(
        "POST /account/avatar",
        1,
        app.post("/account/avatar")
            .acting_as(member)
            .from("/account")
            .attach("photo", Attachment::fake_image("awa.png", 64, 64))
            .await,
    )
    .await?;
    // Retirer une photo absente ne change rien et n'écrit rien : on part du compte relu.
    let member = &User::find(member.id).await?.expect("le compte");
    h.check(
        "DELETE /account/avatar",
        1,
        app.delete("/account/avatar").acting_as(member).from("/account").await,
    )
    .await?;

    Ok(())
}

async fn teams(
    app: &Application,
    h: &mut Harness,
    _mail: &mail::MailFake,
    admin: &User,
    member: &User,
) -> laravel::Result<()> {
    // ----- Équipes -----
    h.check(
        "POST /admin/teams",
        1,
        app.post("/admin/teams")
            .acting_as(admin)
            .from("/admin/teams")
            .inertia(json!({ "name": "Logistique", "member_ids": [] }))
            .await,
    )
    .await?;
    let logistics = Team::first_where(Team::name.eq("Logistique")).await?.expect("l'équipe");
    let team_url = format!("/admin/teams/{}", logistics.id);
    h.check(
        "PUT /admin/teams/{team}",
        1,
        app.put(&team_url)
            .acting_as(admin)
            .from(&team_url)
            .inertia(json!({ "name": "Logistique et achats", "lead_id": null }))
            .await,
    )
    .await?;
    h.check(
        "POST /admin/teams/{team}/members",
        1,
        app.post(format!("{team_url}/members"))
            .acting_as(admin)
            .from(&team_url)
            .inertia(json!({ "user_ids": [member.id] }))
            .await,
    )
    .await?;
    h.check(
        "DELETE /admin/teams/{team}/members/{user}",
        1,
        app.delete(format!("{team_url}/members/{}", member.id))
            .acting_as(admin)
            .from(&team_url)
            .await,
    )
    .await?;
    h.check(
        "DELETE /admin/teams/{team}",
        1,
        app.delete(&team_url)
            .acting_as(admin)
            .from(&team_url)
            .inertia(json!({ "confirmation": "LOGISTIQUE ET ACHATS" }))
            .await,
    )
    .await?;

    Ok(())
}

async fn rbac(
    app: &Application,
    h: &mut Harness,
    _mail: &mail::MailFake,
    admin: &User,
    member: &User,
) -> laravel::Result<()> {
    // ----- Rôles et demandes d'accès -----
    h.check(
        "POST /admin/roles",
        1,
        app.post("/admin/roles")
            .acting_as(admin)
            .from("/admin/roles")
            .inertia(json!({ "label": "Acheteur" }))
            .await,
    )
    .await?;
    let buyer = Role::first_where(Role::label.eq("Acheteur")).await?.expect("le rôle");
    let role_url = format!("/admin/roles/{}", buyer.id);
    h.check(
        "PUT /admin/roles/{role}",
        1,
        app.put(&role_url)
            .acting_as(admin)
            .from(&format!("{role_url}/edit"))
            .inertia(json!({
                "label": "Acheteur", "description": "Commandes.", "requires_two_factor": false,
                "permissions": [{ "capability": "audit.view", "scope": "all" }]
            }))
            .await,
    )
    .await?;
    h.check(
        "POST /admin/roles/{role}/duplicates",
        1,
        app.post(format!("{role_url}/duplicates"))
            .acting_as(admin)
            .from("/admin/roles")
            .inertia(json!({ "label": "Acheteur senior", "copy_description": true }))
            .await,
    )
    .await?;
    let senior = Role::first_where(Role::label.eq("Acheteur senior"))
        .await?
        .expect("la copie");
    h.check(
        "DELETE /admin/roles/{role}",
        1,
        app.delete(format!("/admin/roles/{}", senior.id))
            .acting_as(admin)
            .from("/admin/roles")
            .await,
    )
    .await?;
    let ask = || {
        app.post("/access-requests")
            .acting_as(member)
            .from("/admin/audit")
            .inertia(json!({
                "capability": "audit.view", "path": "/admin/audit",
                "screen": "audit.nav.module", "message": "Pour la revue."
            }))
    };
    h.check("POST /access-requests", 1, ask().await).await?;
    let request = AccessRequest::query()
        .order_by(AccessRequest::id.desc())
        .first()
        .await?
        .expect("la demande");
    h.check(
        "POST /admin/roles/access-requests/{access_request}/refusals",
        1,
        app.post(format!("/admin/roles/access-requests/{}/refusals", request.id))
            .acting_as(admin)
            .from("/admin/roles/access-requests")
            .inertia(json!({}))
            .await,
    )
    .await?;
    let other = User::factory().with_role("other", &[]).create().await?;
    app.post("/access-requests")
        .acting_as(&other)
        .from("/admin/audit")
        .inertia(json!({ "capability": "audit.view", "path": "/admin/audit", "screen": "audit.nav.module" }))
        .await
        .assert_redirect_to("/admin/audit");
    h.skip().await?;
    let request = AccessRequest::query()
        .order_by(AccessRequest::id.desc())
        .first()
        .await?
        .expect("la seconde demande");
    // Accorder écrit la décision ; le rôle donné est sa conséquence, tracée avec elle.
    h.check(
        "POST /admin/roles/access-requests/{access_request}/grants",
        2,
        app.post(format!("/admin/roles/access-requests/{}/grants", request.id))
            .acting_as(admin)
            .from("/admin/roles/access-requests")
            .inertia(json!({ "role_id": buyer.id }))
            .await,
    )
    .await?;

    Ok(())
}

async fn blog(
    app: &Application,
    h: &mut Harness,
    _mail: &mail::MailFake,
    admin: &User,
    _member: &User,
) -> laravel::Result<()> {
    // ----- Blog -----
    h.check(
        "POST /admin/blog/posts",
        1,
        app.post("/admin/blog/posts")
            .acting_as(admin)
            .from("/admin/blog/posts/create")
            .inertia(json!({
                "title": "Bonjour", "summary": "", "content": "<p>Bonjour</p>", "author_id": null,
                "category_id": null, "tag_ids": [], "cover_path": null
            }))
            .await,
    )
    .await?;
    let post = Post::first_where(Post::title.eq("Bonjour")).await?.expect("l'article");
    let post_url = format!("/admin/blog/posts/{}", post.id);
    h.check(
        "PUT /admin/blog/posts/{post}",
        1,
        app.put(&post_url)
            .acting_as(admin)
            .from(&format!("{post_url}/edit"))
            .inertia(json!({
                "title": "Bonjour à tous", "summary": "", "content": "<p>Bonjour</p>", "author_id": null,
                "category_id": null, "tag_ids": [], "cover_path": null
            }))
            .await,
    )
    .await?;
    h.check(
        "POST /admin/blog/posts/{post}/publication",
        1,
        app.post(format!("{post_url}/publication"))
            .acting_as(admin)
            .from("/admin/blog/posts")
            .await,
    )
    .await?;
    h.check(
        "DELETE /admin/blog/posts/{post}/publication",
        1,
        app.delete(format!("{post_url}/publication"))
            .acting_as(admin)
            .from("/admin/blog/posts")
            .await,
    )
    .await?;
    h.check(
        "DELETE /admin/blog/posts/{post}",
        1,
        app.delete(&post_url).acting_as(admin).from("/admin/blog/posts").await,
    )
    .await?;
    for kind in ["categories", "tags"] {
        h.check(
            &format!("POST /admin/blog/{kind}"),
            1,
            app.post(format!("/admin/blog/{kind}"))
                .acting_as(admin)
                .from(&format!("/admin/blog/{kind}"))
                .inertia(json!({ "name": "Événements" }))
                .await,
        )
        .await?;
    }
    let category = Category::first_where(Category::name.eq("Événements"))
        .await?
        .expect("la catégorie");
    h.check(
        "DELETE /admin/blog/categories/{category}",
        1,
        app.delete(format!("/admin/blog/categories/{}", category.id))
            .acting_as(admin)
            .from("/admin/blog/categories")
            .await,
    )
    .await?;
    let tag = Tag::first_where(Tag::name.eq("Événements")).await?.expect("le tag");
    h.check(
        "DELETE /admin/blog/tags/{tag}",
        1,
        app.delete(format!("/admin/blog/tags/{}", tag.id))
            .acting_as(admin)
            .from("/admin/blog/tags")
            .await,
    )
    .await?;
    h.check(
        "POST /admin/blog/authors",
        1,
        app.post("/admin/blog/authors")
            .acting_as(admin)
            .from("/admin/blog/authors/create")
            .inertia(json!({ "name": "Invitée", "bio": "", "user_id": null }))
            .await,
    )
    .await?;
    let guest = Author::first_where(Author::name.eq("Invitée"))
        .await?
        .expect("l'auteur");
    h.check(
        "PUT /admin/blog/authors/{author}",
        1,
        app.put(format!("/admin/blog/authors/{}", guest.id))
            .acting_as(admin)
            .from("/admin/blog/authors")
            .inertia(json!({ "name": "Invitée spéciale", "bio": "", "user_id": null }))
            .await,
    )
    .await?;
    h.check(
        "DELETE /admin/blog/authors/{author}",
        1,
        app.delete(format!("/admin/blog/authors/{}", guest.id))
            .acting_as(admin)
            .from("/admin/blog/authors")
            .await,
    )
    .await?;

    Ok(())
}

async fn auth(
    app: &Application,
    h: &mut Harness,
    mail: &mail::MailFake,
    _admin: &User,
    member: &User,
) -> laravel::Result<()> {
    // ----- Authentification et compte -----
    let ama = User::factory().with_role("ama", &[]).create().await?;
    h.skip().await?;
    h.check(
        "POST /forgot-password",
        1,
        app.post("/forgot-password").form([("email", ama.email.as_str())]).await,
    )
    .await?;
    let sent = mail.sent::<AuthNotice>();
    let url = sent
        .last()
        .expect("le lien")
        .mailable()
        .button
        .as_ref()
        .expect("un bouton")
        .url
        .clone();
    let reset_token = url
        .split("/reset-password/")
        .nth(1)
        .and_then(|rest| rest.split('?').next())
        .expect("le jeton")
        .to_owned();
    h.check(
        "POST /reset-password",
        1,
        app.post("/reset-password")
            .form([
                ("token", reset_token.as_str()),
                ("email", ama.email.as_str()),
                ("password", "un-mot-de-passe-long"),
                ("password_confirmation", "un-mot-de-passe-long"),
            ])
            .await,
    )
    .await?;

    let temporary = User::factory().must_change_password().create().await?;
    h.skip().await?;
    h.check(
        "PUT /password/change",
        1,
        app.put("/password/change")
            .acting_as(&temporary)
            .from("/password/change")
            .form([
                ("first_name", "Yao"),
                ("last_name", "Kouame"),
                ("password", "un-mot-de-passe-long"),
                ("password_confirmation", "un-mot-de-passe-long"),
            ])
            .await,
    )
    .await?;
    h.check(
        "PUT /account/password",
        1,
        app.put("/account/password")
            .acting_as(member)
            .from("/account")
            .form([
                ("current_password", "password"),
                ("password", "un-mot-de-passe-long"),
                ("password_confirmation", "un-mot-de-passe-long"),
            ])
            .await,
    )
    .await?;

    let setup = User::factory().with_role("setup", &[]).create().await?;
    app.post("/two-factor").acting_as(&setup).from("/account").await;
    h.skip().await?;
    let pending = TwoFactorSecret::first_where(TwoFactorSecret::user_id.eq(setup.id))
        .await?
        .expect("le secret en attente");
    let code = current_code(&pending.secret_encrypted);
    h.check(
        "POST /two-factor/confirmation",
        1,
        app.post("/two-factor/confirmation")
            .acting_as(&setup)
            .from("/account")
            .form([("code", code.as_str())])
            .await,
    )
    .await?;
    h.check(
        "POST /two-factor/recovery-codes",
        1,
        app.post("/two-factor/recovery-codes")
            .acting_as(&setup)
            .from("/account")
            .form([("password", "password")])
            .await,
    )
    .await?;
    h.check(
        "DELETE /two-factor",
        1,
        app.delete("/two-factor")
            .acting_as(&setup)
            .from("/account")
            .form([("password", "password")])
            .await,
    )
    .await?;

    h.check("POST /logout", 1, app.post("/logout").acting_as(&setup).await)
        .await?;

    let login = app
        .post("/api/auth/login")
        .json(json!({ "email": setup.email, "password": "password", "device_name": "Pixel" }))
        .await;
    let api_token = login.json()["token"].as_str().expect("le jeton").to_owned();
    h.skip().await?;
    h.check(
        "POST /api/auth/logout",
        1,
        app.post("/api/auth/logout").token(&api_token).await,
    )
    .await?;

    Ok(())
}
