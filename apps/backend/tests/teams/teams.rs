//! Équipes (T4a) : S30, S31, M30 à M34, E30 ; RG-11, RG-24 et un rôle par défaut jamais super.

use app::modules::audit::AuditLogEntry;
use app::modules::auth::{Role, User};
use app::modules::teams::models::{Team, TeamMember};
use app::testing::{InertiaVisit, assert_module_page};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const ADMIN: &[&str] = &[
    "admin.access",
    "teams.view",
    "teams.create",
    "teams.update",
    "teams.manage_members",
    "teams.delete",
    "rbac.assign",
];

async fn admin() -> laravel::Result<User> {
    User::factory().with_role("teams-admin", ADMIN).create().await
}

/// Un rôle ordinaire, que l'équipe donnera à ses membres.
async fn accountant() -> laravel::Result<Role> {
    User::factory().with_role("comptable", &["users.view"]).create().await?;
    Ok(Role::first_where(Role::name.eq("comptable")).await?.expect("rôle"))
}

async fn codes(code: &str) -> laravel::Result<usize> {
    Ok(AuditLogEntry::query()
        .filter(AuditLogEntry::code.eq(code))
        .get()
        .await?
        .len())
}

async fn create(app: &Application, actor: &User, body: serde_json::Value) -> TestResponse {
    app.post("/admin/teams")
        .acting_as(actor)
        .from("/admin/teams")
        .inertia(body)
        .await
}

async fn team_named(name: &str) -> laravel::Result<Team> {
    Ok(Team::first_where(Team::name.eq(name)).await?.expect("équipe"))
}

async fn member_ids(team: &Team) -> laravel::Result<Vec<u64>> {
    let mut ids: Vec<u64> = TeamMember::query()
        .filter(TeamMember::team_id.eq(team.id))
        .get()
        .await?
        .into_iter()
        .map(|member| member.user_id)
        .collect();
    ids.sort_unstable();
    Ok(ids)
}

#[laravel::test]
async fn the_teams_screens_need_teams_view(app: Application) -> laravel::Result<()> {
    let outsider = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    let reader = User::factory()
        .with_role("team-reader", &["admin.access", "teams.view"])
        .create()
        .await?;

    app.get("/admin/teams").acting_as(&outsider).await.assert_forbidden();

    let page = app
        .get("/admin/teams")
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "teams/teams/index");
    page.has_count("teams", 0)
        .equals("can.create", json!(false))
        .equals("views.0.value", json!("grid"))
        .equals("tab_counts.1.route", json!("/admin/teams"));
    // Les fenêtres refusent sans le droit, quel que soit l'écran.
    create(&app, &reader, json!({ "name": "Achats" }))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn creating_a_team_adds_its_lead_and_its_members(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let role = accountant().await?;
    let lead = User::factory().named("Moussa", "Coulibaly").create().await?;
    let member = User::factory().named("Ibrahim", "Cissé").create().await?;

    let response = create(
        &app,
        &admin,
        json!({
            "name": "Achats",
            "description": "Commandes fournisseurs.",
            "icon": "shopping-cart",
            "lead_id": lead.id,
            "default_role_id": role.id,
            "member_ids": [member.id],
        }),
    )
    .await;
    let team = team_named("Achats").await?;
    response.assert_redirect_to(format!("/admin/teams?created={}", team.id));

    assert_eq!(
        team.icon.as_deref(),
        Some("lucide:shopping-cart"),
        "une suggestion, sans appel à Iconify"
    );
    assert!(team.icon_svg.as_deref().is_some_and(|svg| svg.starts_with("<svg")));
    assert_eq!(team.default_role_id, Some(role.id));
    let mut expected = vec![lead.id, member.id];
    expected.sort_unstable();
    assert_eq!(member_ids(&team).await?, expected, "le responsable devient membre");
    assert_eq!(team.lead().await?.map(|lead| lead.user_id), Some(lead.id));
    assert_eq!(codes("team.created").await?, 1);

    let page = app
        .get(format!("/admin/teams?created={}", team.id))
        .acting_as(&admin)
        .await
        .assert_inertia();
    page.equals("created", json!(team.id))
        .equals("teams.0.members", json!(2))
        .equals("teams.0.lead", json!("Moussa Coulibaly"))
        .equals("teams.0.default_role.label", json!("comptable"))
        .equals("members", json!(2));
    Ok(())
}

#[laravel::test]
async fn a_team_name_is_unique_and_its_default_role_is_never_super(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    User::factory().super_admin().create().await?;
    let super_role = Role::first_where(Role::is_super.eq(true)).await?.expect("rôle super");
    create(&app, &admin, json!({ "name": "Finance" }))
        .await
        .assert_redirect();

    create(&app, &admin, json!({ "name": "  finance " }))
        .await
        .assert_redirect_back_with_errors(&["name"]);
    create(
        &app,
        &admin,
        json!({ "name": "Direction", "default_role_id": super_role.id }),
    )
    .await
    .assert_redirect_back_with_errors(&["default_role_id"]);
    let _iconify = laravel::http::client::fake().with("api.iconify.design/*", 404);
    create(
        &app,
        &admin,
        json!({ "name": "Direction", "icon": "lucide:not-an-icon" }),
    )
    .await
    .assert_redirect_back_with_errors(&["icon"]);
    assert_eq!(Team::query().count().await?, 1);
    Ok(())
}

// couvre: RG-24 (le responsable se change parmi les membres et ne disparaît pas)
#[laravel::test]
async fn the_lead_is_chosen_among_members_and_always_kept(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let fatou = User::factory().named("Fatou", "Ndiaye").create().await?;
    let stranger = User::factory().create().await?;
    create(
        &app,
        &admin,
        json!({ "name": "Finance", "lead_id": kofi.id, "member_ids": [fatou.id] }),
    )
    .await;
    let team = team_named("Finance").await?;
    let url = format!("/admin/teams/{}", team.id);

    app.put(&url)
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "name": "Finance", "lead_id": stranger.id }))
        .await
        .assert_redirect_back_with_errors(&["lead_id"]);
    app.put(&url)
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "name": "Finance", "lead_id": null }))
        .await
        .assert_redirect_back_with_errors(&["lead_id"]);

    app.put(&url)
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "name": "Finance et trésorerie", "lead_id": fatou.id }))
        .await
        .assert_redirect_to(&url);
    let team = Team::find_or_fail(team.id).await?;
    assert_eq!(team.name, "Finance et trésorerie");
    assert_eq!(team.lead().await?.map(|lead| lead.user_id), Some(fatou.id));
    assert_eq!(codes("team.lead_changed").await?, 1);
    assert_eq!(codes("team.updated").await?, 1);
    Ok(())
}

// couvre: FR-073, RG-24 (ajouter plusieurs membres, retirer un membre mais pas le responsable)
#[laravel::test]
async fn members_are_added_and_removed_but_not_the_lead(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let adama = User::factory().named("Adama", "Touré").create().await?;
    let esther = User::factory().named("Esther", "Brou").create().await?;
    create(&app, &admin, json!({ "name": "Finance", "lead_id": kofi.id })).await;
    let team = team_named("Finance").await?;
    let url = format!("/admin/teams/{}", team.id);

    let candidates = app
        .get(format!("/admin/teams/candidates?team={}", team.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    let proposed: Vec<u64> = candidates
        .as_array()
        .expect("liste")
        .iter()
        .filter_map(|candidate| candidate["id"].as_u64())
        .collect();
    assert!(!proposed.contains(&kofi.id), "les membres actuels sont masqués");
    assert!(proposed.contains(&adama.id));

    app.post(format!("{url}/members"))
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "user_ids": [adama.id, esther.id, kofi.id] }))
        .await
        .assert_redirect_to(&url);
    assert_eq!(
        member_ids(&team).await?.len(),
        3,
        "un membre n'est pas ajouté deux fois"
    );
    assert_eq!(codes("team.member_added").await?, 2);

    app.delete(format!("{url}/members/{}", kofi.id))
        .acting_as(&admin)
        .from(&url)
        .await
        .assert_redirect_back_with_errors(&["user"]);
    app.delete(format!("{url}/members/{}", adama.id))
        .acting_as(&admin)
        .from(&url)
        .await
        .assert_redirect_to(&url);
    assert!(!member_ids(&team).await?.contains(&adama.id));
    assert_eq!(codes("team.member_removed").await?, 1);

    let page = app.get(&url).acting_as(&admin).await.assert_ok().assert_inertia();
    assert_module_page(&page, "teams/teams/show");
    page.has_count("team.members", 2)
        .equals("team.members.0.name", json!("Kofi Diallo"))
        .equals("team.members.0.is_lead", json!(true))
        .equals("team.confirmation", json!("FINANCE"))
        .equals("activity.0.phrase", json!("teams.activity.member_removed"))
        .equals("activity.0.target", json!("Adama Touré"));
    Ok(())
}

// couvre: CA-16, RG-11 (le nom recopié en majuscules ; les membres quittent l'équipe)
#[laravel::test]
async fn deleting_a_team_needs_its_name(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let member = User::factory().create().await?;
    create(&app, &admin, json!({ "name": "Finance", "member_ids": [member.id] })).await;
    let team = team_named("Finance").await?;
    let url = format!("/admin/teams/{}", team.id);

    app.delete(&url)
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "confirmation": "FINANC" }))
        .await
        .assert_redirect_back_with_errors(&["confirmation"]);
    app.delete(&url)
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "confirmation": "FINANCE" }))
        .await
        .assert_redirect_to("/admin/teams");

    assert_eq!(Team::query().count().await?, 0);
    assert_eq!(TeamMember::query().count().await?, 0);
    assert!(User::find(member.id).await?.is_some(), "le compte reste");
    assert_eq!(codes("team.deleted").await?, 1);
    Ok(())
}
