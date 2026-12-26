//! M29 : actions groupées sur la sélection de S20.

use app::modules::audit::AuditLogEntry;
use app::modules::auth::{Role, User, UserStatus};
use app::modules::settings::{ReferenceList, ReferenceValue};
use app::modules::users::models::{Deactivation, Suspension};
use app::testing::InertiaVisit;
use laravel::model::create;
use laravel::testing::prelude::*;

const MANAGER: &[&str] = &["admin.access", "users.view", "users.suspend", "rbac.assign"];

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

async fn count(code: &str) -> laravel::Result<u64> {
    AuditLogEntry::query()
        .filter(AuditLogEntry::code.eq(code))
        .count()
        .await
}

#[laravel::test]
async fn a_role_is_added_to_each_selected_account_once(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let fatou = User::factory().named("Fatou", "Ndiaye").create().await?;
    let support = Role::named("support", "Support", false).await?;
    fatou.roles().attach(&support).await?;

    app.post("/admin/users/bulk/roles")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "user_ids": [kofi.id, fatou.id], "role_id": support.id }))
        .await
        .assert_redirect_to("/admin/users")
        .assert_session_has("status", "users.bulk.roles_done_one?count=1&role=Support");

    for user in [&kofi, &fatou] {
        assert_eq!(user.roles().query().filter(Role::id.eq(support.id)).count().await?, 1);
    }
    assert_eq!(count("role.assigned").await?, 1, "une trace par compte modifié");
    Ok(())
}

#[laravel::test]
async fn bulk_suspension_leaves_out_myself_and_inactive_accounts(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let fatou = User::factory().named("Fatou", "Ndiaye").create().await?;
    let invited = create!(User::factory() { status: UserStatus::Invited }).await?;
    let reason = reference(ReferenceList::SuspensionReasons, "LONG_ABSENCE").await?;

    app.post("/admin/users/bulk/suspensions")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({
            "user_ids": [manager.id, kofi.id, fatou.id, invited.id],
            "reason_id": reason.id,
            "reactivation": "days_7",
            "notify": false
        }))
        .await
        .assert_redirect_to("/admin/users")
        .assert_session_has("status", "users.bulk.suspended_many?count=2");

    assert_eq!(User::find_or_fail(manager.id).await?.status, UserStatus::Active);
    assert_eq!(User::find_or_fail(invited.id).await?.status, UserStatus::Invited);
    for user in [&kofi, &fatou] {
        assert_eq!(User::find_or_fail(user.id).await?.status, UserStatus::Suspended);
        let suspension = Suspension::current(user.id).await?.expect("suspension");
        assert!(suspension.ends_at.is_some());
    }
    assert_eq!(count("user.suspended").await?, 2);
    Ok(())
}

#[laravel::test]
async fn bulk_deactivation_needs_a_departure_reason_and_spares_the_last_super_admin(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    let manager = User::factory().with_role("manager", MANAGER).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let departure = reference(ReferenceList::DepartureReasons, "END_OF_CONTRACT").await?;
    let suspension = reference(ReferenceList::SuspensionReasons, "SECURITY").await?;

    app.post("/admin/users/bulk/deactivations")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "user_ids": [kofi.id], "reason_id": null }))
        .await
        .assert_redirect_back_with_errors(&["reason_id"]);
    app.post("/admin/users/bulk/deactivations")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "user_ids": [kofi.id], "reason_id": suspension.id }))
        .await
        .assert_redirect_back_with_errors(&["reason_id"]);

    app.post("/admin/users/bulk/deactivations")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "user_ids": [admin.id, manager.id, kofi.id], "reason_id": departure.id }))
        .await
        .assert_redirect_to("/admin/users")
        .assert_session_has("status", "users.bulk.deactivated_one?count=1");

    assert_eq!(User::find_or_fail(kofi.id).await?.status, UserStatus::Deactivated);
    assert_eq!(User::find_or_fail(admin.id).await?.status, UserStatus::Active);
    assert_eq!(User::find_or_fail(manager.id).await?.status, UserStatus::Active);
    assert_eq!(
        Deactivation::query()
            .filter(Deactivation::user_id.eq(kofi.id))
            .count()
            .await?,
        1
    );
    Ok(())
}

#[laravel::test]
async fn bulk_actions_need_their_right(app: Application) -> laravel::Result<()> {
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    let kofi = User::factory().create().await?;
    let role = Role::named("support", "Support", false).await?;

    app.post("/admin/users/bulk/roles")
        .acting_as(&viewer)
        .inertia(json!({ "user_ids": [kofi.id], "role_id": role.id }))
        .await
        .assert_forbidden();
    app.post("/admin/users/bulk/suspensions")
        .acting_as(&viewer)
        .inertia(json!({ "user_ids": [kofi.id], "reason_id": 1, "reactivation": "manual" }))
        .await
        .assert_forbidden();
    Ok(())
}
