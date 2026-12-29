//! Portées « Équipe » (CA-14, D-123) : la liste, ses indicateurs, la recherche, la fiche, les
//! actions et les écrans d'équipes ne montrent que ses équipes ; le reste répond 404.

use app::modules::auth::{Role, RoleCapability, User, UserStatus};
use app::modules::settings::{ReferenceList, ReferenceValue};
use app::modules::teams::models::{Team, TeamMember};
use app::testing::InertiaVisit;
use laravel::model::create;
use laravel::testing::prelude::*;

const TEAM_RIGHTS: &[&str] = &["users.view", "users.suspend", "teams.view", "teams.manage_members"];

/// Un chef d'équipe : ses droits en portée « Équipe », l'accès à l'administration en plus.
async fn team_lead() -> laravel::Result<User> {
    let role = Role::named("chef", "Chef d'équipe", false).await?;
    RoleCapability::grant(&role, TEAM_RIGHTS).await?;
    RoleCapability::query()
        .filter(RoleCapability::role_id.eq(role.id))
        .update()
        .scope("team")
        .await?;
    RoleCapability::grant(&role, &["admin.access"]).await?;
    let lead = User::factory().named("Ibrahim", "Sow").create().await?;
    lead.roles().attach(&role).await?;
    Ok(lead)
}

async fn team_of(name: &str, members: &[&User]) -> laravel::Result<Team> {
    let team = create!(Team { name }).await?;
    for member in members {
        create!(TeamMember {
            team_id: team.id,
            user_id: member.id,
            is_lead: false,
        })
        .await?;
    }
    Ok(team)
}

#[laravel::test]
async fn a_team_scope_only_reaches_its_teams(app: Application) -> laravel::Result<()> {
    let lead = team_lead().await?;
    let awa = User::factory().named("Awa", "Mensah").create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let ventes = team_of("Ventes", &[&lead, &awa]).await?;
    let finance = team_of("Finance", &[&kofi]).await?;

    let page = app
        .get("/admin/users")
        .acting_as(&lead)
        .await
        .assert_ok()
        .assert_inertia();
    page.has_count("users.data", 2)
        .equals("stats.accounts", json!(2))
        .equals("stats.teams", json!(1));

    app.get(format!("/admin/users/{}", awa.id))
        .acting_as(&lead)
        .await
        .assert_ok();
    app.get(format!("/admin/users/{}", kofi.id))
        .acting_as(&lead)
        .await
        .assert_not_found();
    app.get(format!("/admin/users/{}/teams", kofi.id))
        .acting_as(&lead)
        .await
        .assert_not_found();

    let hits = app
        .get("/admin/users/lookup?q=Diallo")
        .acting_as(&lead)
        .await
        .assert_ok()
        .json();
    assert_eq!(hits, json!([]), "la recherche ne trouve pas hors de sa portée");

    app.get("/admin/teams")
        .acting_as(&lead)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("teams", 1)
        .equals("teams.0.name", json!("Ventes"));
    app.get(format!("/admin/teams/{}", ventes.id))
        .acting_as(&lead)
        .await
        .assert_ok();
    app.get(format!("/admin/teams/{}", finance.id))
        .acting_as(&lead)
        .await
        .assert_not_found();
    app.post(format!("/admin/teams/{}/members", finance.id))
        .acting_as(&lead)
        .inertia(json!({ "user_ids": [awa.id] }))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn actions_out_of_scope_answer_404_and_bulk_ones_skip_them(app: Application) -> laravel::Result<()> {
    let lead = team_lead().await?;
    let awa = User::factory().named("Awa", "Mensah").create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    team_of("Ventes", &[&lead, &awa]).await?;
    team_of("Finance", &[&kofi]).await?;
    let reason = create!(ReferenceValue {
        list_code: ReferenceList::SuspensionReasons.code(),
        code: "LONG_ABSENCE",
        label_fr: "Absence",
        label_en: "Absence",
        position: 1,
        active: true,
    })
    .await?;

    app.post(format!("/admin/users/{}/suspension", kofi.id))
        .acting_as(&lead)
        .inertia(json!({ "reason_id": reason.id, "reactivation": "manual", "notify": false }))
        .await
        .assert_not_found();

    app.post("/admin/users/bulk/suspensions")
        .acting_as(&lead)
        .from("/admin/users")
        .inertia(json!({
            "user_ids": [awa.id, kofi.id],
            "reason_id": reason.id,
            "reactivation": "manual",
            "notify": false
        }))
        .await
        .assert_redirect_to("/admin/users");
    let status = |user: &User| {
        let id = user.id;
        async move { Ok::<_, laravel::Error>(User::find_or_fail(id).await?.status) }
    };
    assert_eq!(status(&awa).await?, UserStatus::Suspended);
    assert_eq!(status(&kofi).await?, UserStatus::Active, "hors de sa portée");
    Ok(())
}

#[laravel::test]
async fn without_the_right_it_stays_403(app: Application) -> laravel::Result<()> {
    let stranger = User::factory()
        .with_role("visiteur", &["admin.access"])
        .create()
        .await?;
    let kofi = User::factory().create().await?;
    app.get(format!("/admin/users/{}", kofi.id))
        .acting_as(&stranger)
        .await
        .assert_forbidden();
    Ok(())
}
