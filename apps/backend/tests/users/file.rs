//! La fiche utilisateur (U2) : Profil, Rôles, Sessions, Activité, suspension et réactivation.

use app::modules::audit::AuditLogEntry;
use app::modules::auth::{ApiToken, Role, User, UserStatus};
use app::modules::settings::{ReferenceList, ReferenceValue};
use app::modules::users::actions::{deactivate_user, lift_expired_suspensions};
use app::modules::users::mail::Notice;
use app::modules::users::models::{Deactivation, Suspension, UserProfile};
use app::testing::{InertiaVisit, assert_module_page};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

use app::modules::core::audit::Origin;

const MANAGER: &[&str] = &[
    "admin.access",
    "users.view",
    "users.update",
    "users.suspend",
    "rbac.assign",
    "audit.view",
];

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

async fn audit_codes(user_id: u64) -> laravel::Result<Vec<String>> {
    let entries = AuditLogEntry::query()
        .filter(AuditLogEntry::target_id.eq(user_id))
        .order_by(AuditLogEntry::id.asc())
        .get()
        .await?;
    Ok(entries.into_iter().map(|entry| entry.code).collect())
}

#[laravel::test]
async fn the_profile_tab_shows_the_file(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let site = reference(ReferenceList::Sites, "PLATEAU").await?;
    create!(UserProfile {
        user_id: kofi.id,
        job_title_id: None::<u64>,
        site_id: Some(site.id),
        manager_id: Some(manager.id),
    })
    .await?;

    let page = app
        .get(format!("/admin/users/{}", kofi.id))
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "users/users/show");
    page.equals("file.name", json!("Kofi Diallo"))
        .equals("file.first_name", json!("Kofi"))
        .equals("file.is_me", json!(false))
        .equals("file.can.suspend", json!(true))
        .has_count("file.tabs", 5)
        .equals("file.tabs.2.href", json!(format!("/admin/users/{}/teams", kofi.id)))
        .equals("file.team", json!(null))
        .equals("custom_fields.employee_number", json!(format!("MZ-{:04}", kofi.id)))
        .equals("profile.last_name", json!("Diallo"))
        .equals("profile.site_id", json!(site.id))
        .equals("profile.manager_id", json!(manager.id))
        .equals("options.sites.0.label_fr", json!("PLATEAU fr"))
        .equals("account.internal_id", json!(format!("USR-{:04}", kofi.id)));

    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    app.get(format!("/admin/users/{}", kofi.id))
        .acting_as(&viewer)
        .await
        .assert_inertia()
        .equals("file.can.update", json!(false))
        .has_count("file.tabs", 4);
    Ok(())
}

#[laravel::test]
async fn the_teams_tab_shows_the_mockup_membership_until_u4(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let mut kofi = User::factory().named("Kofi", "Diallo").create().await?;
    update!(kofi {
        email: "kofi.diallo@mzgroupe.ci"
    })
    .await?;

    let page = app
        .get(format!("/admin/users/{}/teams", kofi.id))
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "users/users/teams");
    page.equals("file.team.name", json!("Finance"))
        .equals("file.team.lead", json!(true))
        .equals("file.mfa_enabled", json!(false))
        .equals("file.tabs.2.active", json!(true))
        .has_count("teams", 1)
        .equals("teams.0.members", json!(9))
        .equals("teams.0.inherited_role", json!("Comptable"))
        .has_count("team_options", 6)
        .equals("team_options.0.name", json!("Direction"));

    let other = User::factory().create().await?;
    app.get(format!("/admin/users/{}/teams", other.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("teams", 0)
        .equals("file.mfa_enabled", json!(false));
    Ok(())
}

#[laravel::test]
async fn updating_the_profile_records_what_changed(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let title = reference(ReferenceList::JobTitles, "DEV").await?;
    let url = format!("/admin/users/{}", kofi.id);

    app.put(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({
            "first_name": "Kofi", "last_name": "Mensah", "email": kofi.email,
            "phone": "+225 07 08 09 10 11", "locale": "en", "timezone": "Africa/Abidjan",
            "job_title_id": title.id, "site_id": null, "manager_id": manager.id
        }))
        .await
        .assert_redirect_to(&url)
        .assert_session_has("status", "users.profile.saved?name=Kofi%20Mensah");

    let kofi = User::find_or_fail(kofi.id).await?;
    assert_eq!(kofi.name, "Kofi Mensah");
    assert_eq!(kofi.phone.as_deref(), Some("+2250708091011"));
    let profile = UserProfile::of(kofi.id).await?.expect("profil");
    assert_eq!(
        (profile.job_title_id, profile.manager_id),
        (Some(title.id), Some(manager.id))
    );

    let entry = AuditLogEntry::first_where(AuditLogEntry::code.eq("user.updated"))
        .await?
        .expect("journalisé");
    assert_eq!(entry.actor_id, Some(manager.id));
    assert_eq!(entry.before.expect("avant")["last_name"], "Diallo");
    assert_eq!(entry.after.expect("après")["last_name"], "Mensah");
    Ok(())
}

#[laravel::test]
async fn the_profile_refuses_a_bad_phone_a_taken_phone_or_self_as_manager(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let mut other = User::factory().create().await?;
    update!(other {
        phone: Some("+2250700000000")
    })
    .await?;
    let kofi = User::factory().create().await?;
    let url = format!("/admin/users/{}", kofi.id);
    let base = |phone: &str, manager_id: u64| json!({ "first_name": "K", "last_name": "D", "email": kofi.email, "phone": phone, "manager_id": manager_id });

    app.put(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(base("0708", manager.id))
        .await
        .assert_redirect_back_with_errors(&["phone"]);
    app.put(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(base("+225 07 00 00 00 00", manager.id))
        .await
        .assert_redirect_back_with_errors(&["phone"]);
    app.put(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(base("+2250799999999", kofi.id))
        .await
        .assert_redirect_back_with_errors(&["manager_id"]);
    Ok(())
}

#[laravel::test]
async fn suspending_closes_access_and_needs_a_reason(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    token_for(&kofi).await?;
    let reason = reference(ReferenceList::SuspensionReasons, "LONG_ABSENCE").await?;
    let wrong_list = reference(ReferenceList::Sites, "PLATEAU").await?;
    let url = format!("/admin/users/{}", kofi.id);
    let suspend = format!("{url}/suspension");

    app.post(&suspend)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "reason_id": wrong_list.id, "reactivation": "manual" }))
        .await
        .assert_redirect_back_with_errors(&["reason_id"]);

    app.post(&suspend)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "reason_id": reason.id, "reactivation": "days_30", "comment": "Congé" }))
        .await
        .assert_redirect_to(&url)
        .assert_session_has("status", "users.suspend.done?name=Kofi%20Diallo&count=1");

    let kofi = User::find_or_fail(kofi.id).await?;
    assert_eq!(kofi.status, UserStatus::Suspended);
    assert_eq!(
        ApiToken::query().filter(ApiToken::user_id.eq(kofi.id)).count().await?,
        0
    );
    let suspension = Suspension::current(kofi.id).await?.expect("suspension");
    assert_eq!(suspension.reason_id, reason.id);
    assert_eq!(suspension.suspended_by, Some(manager.id));
    assert!(suspension.ends_at.is_some());
    assert!(audit_codes(kofi.id).await?.contains(&"user.suspended".to_owned()));

    app.get(&url)
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("file.banner.status", json!("suspended"))
        .equals("file.banner.reason.label_fr", json!("LONG_ABSENCE fr"));

    app.post(&suspend)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "reason_id": reason.id, "reactivation": "manual" }))
        .await
        .assert_redirect_back_with_errors(&["user"]);
    Ok(())
}

#[laravel::test]
async fn nobody_suspends_themselves_or_the_last_super_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let reason = reference(ReferenceList::SuspensionReasons, "SECURITY").await?;
    let body = json!({ "reason_id": reason.id, "reactivation": "manual" });

    let mine = format!("/admin/users/{}", manager.id);
    app.post(format!("{mine}/suspension"))
        .acting_as(&manager)
        .from(&mine)
        .inertia(body.clone())
        .await
        .assert_redirect_back_with_errors(&["user"]);

    let theirs = format!("/admin/users/{}", admin.id);
    app.post(format!("{theirs}/suspension"))
        .acting_as(&manager)
        .from(&theirs)
        .inertia(body)
        .await
        .assert_redirect_back_with_errors(&["user"]);
    assert_eq!(User::find_or_fail(admin.id).await?.status, UserStatus::Active);
    Ok(())
}

#[laravel::test]
async fn reactivating_lifts_a_suspension_or_a_deactivation(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let mut jean = User::factory().named("Jean", "Kouassi").create().await?;
    let departure = reference(ReferenceList::DepartureReasons, "VOLUNTARY").await?;

    deactivate_user::handle(&manager, &mut jean, departure.id, None, &Origin::system()).await?;
    assert_eq!(User::find_or_fail(jean.id).await?.status, UserStatus::Deactivated);

    let url = format!("/admin/users/{}", jean.id);
    app.get(&url)
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("file.banner.status", json!("deactivated"));

    app.post(format!("{url}/reactivation"))
        .acting_as(&manager)
        .from(&url)
        .await
        .assert_redirect_to(&url)
        .assert_session_has("status", "users.reactivation.done?name=Jean%20Kouassi");

    assert_eq!(User::find_or_fail(jean.id).await?.status, UserStatus::Active);
    assert!(Deactivation::current(jean.id).await?.is_none());
    assert_eq!(
        audit_codes(jean.id).await?,
        ["user.deactivated".to_owned(), "user.reactivated".to_owned()]
    );

    app.post(format!("{url}/reactivation"))
        .acting_as(&manager)
        .from(&url)
        .await
        .assert_redirect_back_with_errors(&["user"]);
    Ok(())
}

#[laravel::test]
async fn expired_suspensions_are_lifted_by_the_schedule(_app: Application) -> laravel::Result<()> {
    let yao = User::factory().status(UserStatus::Suspended).create().await?;
    let kept = User::factory().status(UserStatus::Suspended).create().await?;
    let reason = reference(ReferenceList::SuspensionReasons, "UNPAID_LEAVE").await?;
    for (user, days) in [(&yao, -1), (&kept, 10)] {
        create!(Suspension {
            user_id: user.id,
            reason_id: reason.id,
            comment: None::<String>,
            starts_at: laravel::now().minus(20.days()),
            ends_at: Some(laravel::now().plus((days as i64).days()).timestamp()),
            suspended_by: None::<u64>,
            lifted_at: None::<laravel::time::Timestamp>,
            lifted_by: None::<u64>,
        })
        .await?;
    }

    lift_expired_suspensions::handle().await?;

    assert_eq!(User::find_or_fail(yao.id).await?.status, UserStatus::Active);
    assert_eq!(User::find_or_fail(kept.id).await?.status, UserStatus::Suspended);
    assert_eq!(audit_codes(yao.id).await?, ["user.suspension_lifted".to_owned()]);
    Ok(())
}

#[laravel::test]
async fn assigning_and_removing_a_role(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let accountant = Role::named("accountant", "Comptable", false).await?;
    let url = format!("/admin/users/{}/roles", kofi.id);

    let support = Role::named("support", "Support", false).await?;
    app.post(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "role_ids": [accountant.id, support.id] }))
        .await
        .assert_redirect_to(&url);
    // Déjà attribués : ignorés, rien n'est ajouté en double.
    app.post(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "role_ids": [accountant.id] }))
        .await
        .assert_redirect_to(&url);
    app.post(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "role_ids": [] }))
        .await
        .assert_redirect_back_with_errors(&["role_ids"]);
    app.delete(format!("{url}/{}", support.id))
        .acting_as(&manager)
        .from(&url)
        .await
        .assert_redirect_to(&url);

    let page = app.get(&url).acting_as(&manager).await.assert_ok().assert_inertia();
    assert_module_page(&page, "users/users/roles");
    page.has_count("assigned", 1)
        .equals("assigned.0.label", json!("Comptable"))
        .equals("assigned.0.assigned_by", json!(manager.name))
        .has_count("assigned.0.capabilities", 0);

    app.delete(format!("{url}/{}", accountant.id))
        .acting_as(&manager)
        .from(&url)
        .await
        .assert_redirect_to(&url);
    assert!(kofi.roles().get().await?.is_empty());
    assert_eq!(
        audit_codes(kofi.id).await?,
        ["role.assigned", "role.assigned", "role.unassigned", "role.unassigned"].map(str::to_owned)
    );
    Ok(())
}

#[laravel::test]
async fn the_last_super_admin_keeps_the_role(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let role = Role::first_where(Role::name.eq(Role::SUPER_ADMIN))
        .await?
        .expect("rôle");
    let url = format!("/admin/users/{}/roles", admin.id);

    app.delete(format!("{url}/{}", role.id))
        .acting_as(&manager)
        .from(&url)
        .await
        .assert_redirect_back_with_errors(&["user"]);

    let second = User::factory().super_admin().create().await?;
    app.delete(format!("{url}/{}", role.id))
        .acting_as(&admin)
        .from(&url)
        .await
        .assert_redirect_back_with_errors(&["user"]);
    app.delete(format!("{url}/{}", role.id))
        .acting_as(&second)
        .from(&url)
        .await
        .assert_redirect_to(&url);
    Ok(())
}

#[laravel::test]
async fn the_permission_grid_follows_the_catalog(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;

    let page = app
        .get(format!("/admin/users/{}/roles", viewer.id))
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia();
    page.has_count("grid.columns", 6)
        .equals("grid.columns.0", json!("view"));
    let groups = page
        .prop("grid.groups")
        .and_then(|groups| groups.as_array())
        .expect("groupes");
    let accounts = groups
        .iter()
        .flat_map(|group| group["resources"].as_array().cloned().unwrap_or_default())
        .find(|resource| resource["label"] == "users.grid.accounts")
        .expect("ressource comptes");
    assert_eq!(accounts["cells"][0]["granted"], true, "Voir");
    assert_eq!(accounts["cells"][1]["granted"], false, "Créer");
    assert_eq!(
        accounts["cells"][3]["granted"],
        json!(null),
        "aucune suppression (D-052)"
    );
    // Les cartes « Autres droits » de la maquette montrent aussi les droits non accordés.
    let others = accounts["others"].as_array().expect("autres droits");
    assert!(!others.is_empty(), "autres droits des comptes");
    assert!(
        others.iter().all(|other| other["granted"] == false),
        "le rôle « viewer » n'accorde aucun autre droit : {others:?}"
    );
    Ok(())
}

#[laravel::test]
async fn signing_out_closes_every_session(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().create().await?;
    token_for(&kofi).await?;
    token_for(&kofi).await?;
    let url = format!("/admin/users/{}/sessions", kofi.id);

    let page = app.get(&url).acting_as(&manager).await.assert_ok().assert_inertia();
    assert_module_page(&page, "users/users/sessions");
    page.has_count("file.sessions", 2)
        .equals("file.sessions.0.kind", json!("mobile"));

    app.post(format!("/admin/users/{}/sign-outs", kofi.id))
        .acting_as(&manager)
        .from(&url)
        .await
        .assert_redirect_to(&url)
        .assert_session_has("status", "users.sessions.all_closed?count=2");
    assert_eq!(
        ApiToken::query().filter(ApiToken::user_id.eq(kofi.id)).count().await?,
        0
    );
    assert_eq!(audit_codes(kofi.id).await?, ["user.sessions_revoked".to_owned()]);
    Ok(())
}

#[laravel::test]
async fn logins_are_journaled_and_shown_in_the_history(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().create().await?;

    app.post("/login")
        .inertia(json!({ "email": kofi.email, "password": "mauvais" }))
        .await;
    app.post("/login")
        .inertia(json!({ "email": kofi.email, "password": "password" }))
        .await;
    assert_eq!(
        audit_codes(kofi.id).await?,
        ["auth.login_failed".to_owned(), "auth.login".to_owned()]
    );

    app.get(format!("/admin/users/{}/sessions", kofi.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("history", 2)
        .equals("history.0.success", json!(true))
        .equals("history.1.success", json!(false));
    Ok(())
}

#[laravel::test]
async fn the_activity_tab_needs_audit_view_and_filters(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    let kofi = User::factory().create().await?;
    let accountant = Role::named("accountant", "Comptable", false).await?;
    let roles = format!("/admin/users/{}/roles", kofi.id);
    app.post(&roles)
        .acting_as(&manager)
        .from(&roles)
        .inertia(json!({ "role_ids": [accountant.id] }))
        .await;
    app.post(format!("/admin/users/{}/sign-outs", kofi.id))
        .acting_as(&manager)
        .from(&roles)
        .await;

    let url = format!("/admin/users/{}/activity", kofi.id);
    app.get(&url).acting_as(&viewer).await.assert_forbidden();

    let page = app.get(&url).acting_as(&manager).await.assert_ok().assert_inertia();
    assert_module_page(&page, "users/users/activity");
    page.has_count("entries", 2)
        .equals("total", json!(2))
        .equals("filter", json!("all"))
        .equals(
            "entries.1.message",
            json!("users.activity.role_assigned?role=Comptable"),
        );

    app.get(format!("{url}?filter=roles"))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("entries", 1)
        .equals("entries.0.kind", json!("role"));
    Ok(())
}

#[laravel::test]
async fn activity_is_scoped_to_the_account(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let mut target = User::factory().create().await?;
    let departure = reference(ReferenceList::DepartureReasons, "RETIREMENT").await?;
    deactivate_user::handle(
        &actor,
        &mut target,
        departure.id,
        Some("Fin".to_owned()),
        &Origin::system(),
    )
    .await?;

    let deactivation = Deactivation::current(target.id).await?.expect("désactivation");
    assert_eq!(deactivation.deactivated_by, Some(actor.id));
    assert_eq!(deactivation.comment.as_deref(), Some("Fin"));
    assert!(audit_codes(actor.id).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn suspending_can_notify_the_person_by_email(app: Application) -> laravel::Result<()> {
    let mail = laravel::mail::fake();
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let reason = reference(ReferenceList::SuspensionReasons, "LONG_ABSENCE").await?;
    let url = format!("/admin/users/{}", kofi.id);

    app.post(format!("{url}/suspension"))
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "reason_id": reason.id, "reactivation": "manual", "notify": true }))
        .await
        .assert_redirect_to(&url);

    mail.assert_queued_where::<Notice>(|email| {
        email.has_to(kofi.email.as_str()) && email.mailable().kind == "suspension"
    });
    Ok(())
}

#[laravel::test]
async fn resetting_a_password_sends_a_link_or_gives_a_temporary_one(app: Application) -> laravel::Result<()> {
    let mail = laravel::mail::fake();
    let manager = User::factory()
        .with_role("manager", &["admin.access", "users.view", "users.reset_password"])
        .create()
        .await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    token_for(&kofi).await?;
    let url = format!("/admin/users/{}", kofi.id);
    let reset = format!("{url}/password-reset");

    app.get(&url)
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("file.can.reset_password", json!(true));

    app.post(&reset)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "method": "link", "sign_out": false }))
        .await
        .assert_redirect_to(&url);
    mail.assert_queued_where::<Notice>(|email| {
        email.has_to(kofi.email.as_str()) && email.mailable().kind == "password_reset"
    });
    assert_eq!(
        ApiToken::query().filter(ApiToken::user_id.eq(kofi.id)).count().await?,
        1
    );

    app.post(&reset)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "method": "temporary", "sign_out": true }))
        .await
        .assert_redirect_to(&url)
        .assert_session_has("status", "users.password_reset.temporary_done?name=Kofi%20Diallo");
    let kofi = User::find_or_fail(kofi.id).await?;
    assert!(kofi.must_change_password);
    assert_eq!(
        ApiToken::query().filter(ApiToken::user_id.eq(kofi.id)).count().await?,
        0
    );
    assert!(audit_codes(kofi.id).await?.contains(&"user.password_reset".to_owned()));

    app.post(format!("/admin/users/{}/password-reset", manager.id))
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "method": "temporary", "sign_out": true }))
        .await
        .assert_redirect_back_with_errors(&["user"]);
    Ok(())
}

#[laravel::test]
async fn a_profile_photo_is_stored_replaced_and_removed(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let file = format!("/admin/users/{}", kofi.id);
    let url = format!("{file}/avatar");

    app.post(&url)
        .acting_as(&manager)
        .from(&file)
        .attach("photo", Attachment::fake_image("kofi.png", 64, 64))
        .await
        .assert_redirect_to(&file);
    let first = User::find_or_fail(kofi.id).await?.avatar_path.expect("photo");
    assert!(first.starts_with("avatars/"), "{first}");
    disk.assert_exists(&first).await;
    app.get(&file)
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("file.avatar_url", json!(format!("/storage/{first}")));

    app.post(&url)
        .acting_as(&manager)
        .from(&file)
        .attach("photo", Attachment::fake_image("kofi-2.png", 32, 32))
        .await
        .assert_redirect_to(&file);
    let second = User::find_or_fail(kofi.id).await?.avatar_path.expect("photo");
    disk.assert_missing(&first).await;
    disk.assert_exists(&second).await;

    app.post(&url)
        .acting_as(&manager)
        .from(&file)
        .attach("photo", Attachment::fake("notes.pdf", 10))
        .await
        .assert_redirect_back_with_errors(&["photo"]);

    app.delete(&url)
        .acting_as(&manager)
        .from(&file)
        .await
        .assert_redirect_to(&file);
    assert!(User::find_or_fail(kofi.id).await?.avatar_path.is_none());
    disk.assert_missing(&second).await;
    assert_eq!(
        audit_codes(kofi.id).await?,
        ["user.avatar_updated", "user.avatar_updated", "user.avatar_removed"].map(str::to_owned)
    );

    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    app.post(&url)
        .acting_as(&viewer)
        .from(&file)
        .attach("photo", Attachment::fake_image("kofi.png", 64, 64))
        .await
        .assert_forbidden();
    Ok(())
}
