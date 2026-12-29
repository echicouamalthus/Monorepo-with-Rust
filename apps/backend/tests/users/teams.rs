//! Les équipes vues depuis les écrans utilisateurs (J1b) : colonne et filtre de S20, onglet
//! Équipes de la fiche, « Ajouter à une équipe », M29 « Changer d'équipe » et l'équipe de S25.

use app::modules::auth::{Role, User};
use app::modules::teams::models::{Team, TeamMember};
use app::testing::{InertiaVisit, assert_module_page};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const MEMBERS: &[&str] = &["admin.access", "users.view", "teams.view", "teams.manage_members"];

async fn team(name: &str, role: Option<&Role>) -> laravel::Result<Team> {
    create!(Team {
        name,
        default_role_id: role.map(|role| role.id),
    })
    .await
}

async fn join(team: &Team, user: &User, lead: bool) -> laravel::Result<()> {
    create!(TeamMember {
        team_id: team.id,
        user_id: user.id,
        is_lead: lead,
    })
    .await?;
    Ok(())
}

async fn teams_of(user: &User) -> laravel::Result<Vec<u64>> {
    let mut ids: Vec<u64> = TeamMember::query()
        .filter(TeamMember::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .map(|member| member.team_id)
        .collect();
    ids.sort_unstable();
    Ok(ids)
}

#[laravel::test]
async fn the_teams_tab_lists_the_active_memberships(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("chef", MEMBERS).create().await?;
    let accountant = Role::named("accountant", "Comptable", false).await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let finance = team("Finance", Some(&accountant)).await?;
    let direction = team("Direction", None).await?;
    let mut archived = team("Archives", None).await?;
    update!(archived { active: false }).await?;
    join(&finance, &kofi, true).await?;
    join(&finance, &User::factory().create().await?, false).await?;
    join(&archived, &kofi, false).await?;

    let page = app
        .get(format!("/admin/users/{}/teams", kofi.id))
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "users/users/teams");
    page.equals("file.team.name", json!("Finance"))
        .equals("file.team.lead", json!(true))
        .equals("file.team.inherited_role", json!("Comptable"))
        .has_count("teams", 1)
        .equals("teams.0.members", json!(2))
        .equals("teams.0.href", json!(format!("/admin/teams/{}", finance.id)))
        .equals("teams.0.inherited_role", json!("Comptable"))
        .has_count("team_options", 1)
        .equals("team_options.0.id", json!(direction.id))
        .equals("can_join", json!(true))
        .equals("can_lead", json!(false))
        .equals("can_view_team", json!(true));
    Ok(())
}

#[laravel::test]
async fn joining_a_team_from_the_file(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("chef", MEMBERS).create().await?;
    let viewer = User::factory()
        .with_role("lecteur", &["admin.access", "users.view"])
        .create()
        .await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    let awa = User::factory().named("Awa", "Mensah").create().await?;
    let ventes = team("Ventes", None).await?;
    join(&ventes, &awa, true).await?;
    let accountant = Role::named("accountant", "Comptable", false).await?;
    let finance = team("Finance", Some(&accountant)).await?;
    let url = format!("/admin/users/{}/teams", kofi.id);

    app.post(&url)
        .acting_as(&viewer)
        .from(&url)
        .inertia(json!({ "team_id": ventes.id }))
        .await
        .assert_forbidden();

    app.post(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "team_id": ventes.id, "lead": true }))
        .await
        .assert_forbidden();

    app.post(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "team_id": ventes.id }))
        .await
        .assert_redirect_to(&url)
        .assert_session_has("status", "teams.members.added_one?name=Kofi%20Diallo&team=Ventes");
    assert_eq!(teams_of(&kofi).await?, [ventes.id]);

    // D-123 : le rôle par défaut de Finance demande aussi `rbac.assign`.
    app.post(&url)
        .acting_as(&manager)
        .from(&url)
        .inertia(json!({ "team_id": finance.id }))
        .await
        .assert_redirect_back_with_errors(&["user_ids"]);

    let lead = User::factory()
        .with_role(
            "responsable",
            &["admin.access", "users.view", "teams.update", "teams.manage_members"],
        )
        .create()
        .await?;
    app.post(format!("/admin/users/{}/teams", kofi.id))
        .acting_as(&lead)
        .from(&url)
        .inertia(json!({ "team_id": ventes.id, "lead": true }))
        .await
        .assert_redirect_to(&url);
    assert_eq!(ventes.lead().await?.map(|member| member.user_id), Some(kofi.id));
    Ok(())
}

#[laravel::test]
async fn changing_team_adds_or_replaces_but_keeps_the_teams_they_lead(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("chef", MEMBERS).create().await?;
    let kofi = User::factory().create().await?;
    let awa = User::factory().create().await?;
    let finance = team("Finance", None).await?;
    let direction = team("Direction", None).await?;
    let ventes = team("Ventes", None).await?;
    join(&finance, &kofi, false).await?;
    join(&direction, &awa, true).await?;

    app.post("/admin/users/bulk/teams")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "user_ids": [kofi.id, awa.id], "team_id": ventes.id, "mode": "add" }))
        .await
        .assert_redirect_to("/admin/users")
        .assert_session_has("status", "users.bulk.team_done_many?count=2&team=Ventes");
    assert_eq!(teams_of(&kofi).await?, [finance.id, ventes.id]);

    app.post("/admin/users/bulk/teams")
        .acting_as(&manager)
        .from("/admin/users")
        .inertia(json!({ "user_ids": [kofi.id, awa.id], "team_id": ventes.id, "mode": "replace" }))
        .await
        .assert_redirect_to("/admin/users");
    assert_eq!(teams_of(&kofi).await?, [ventes.id]);
    assert_eq!(
        teams_of(&awa).await?,
        [direction.id, ventes.id],
        "elle dirige Direction (RG-24)"
    );
    Ok(())
}

#[laravel::test]
async fn the_list_shows_and_filters_the_teams(app: Application) -> laravel::Result<()> {
    let manager = User::factory().with_role("chef", MEMBERS).create().await?;
    let kofi = User::factory().named("Kofi", "Diallo").create().await?;
    User::factory().named("Awa", "Mensah").create().await?;
    let finance = team("Finance", None).await?;
    let ventes = team("Ventes", None).await?;
    join(&ventes, &kofi, false).await?;
    join(&finance, &kofi, true).await?;

    let page = app
        .get(format!("/admin/users?teams={},9999", finance.id))
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia();
    page.has_count("users.data", 1)
        .equals("users.data.0.team", json!("Finance"))
        .equals("users.data.0.other_teams", json!(["Ventes"]))
        .equals("selected_teams", json!([finance.id.to_string()]))
        .has_count("team_options", 2);
    Ok(())
}

#[laravel::test]
async fn invited_accounts_join_the_chosen_team(app: Application) -> laravel::Result<()> {
    let _mail = laravel::mail::fake();
    let inviter = User::factory()
        .with_role("rh", &["admin.access", "users.view", "users.invite"])
        .create()
        .await?;
    let accountant = Role::named("accountant", "Comptable", false).await?;
    let finance = team("Finance", Some(&accountant)).await?;
    let ventes = team("Ventes", None).await?;
    let body = |team_id: u64| json!({ "mode": "invite", "entries": [{ "email": "nina@exemple.com", "phone": null }], "role_ids": [], "team_id": team_id });

    app.post("/admin/users")
        .acting_as(&inviter)
        .from("/admin/users")
        .inertia(body(finance.id))
        .await
        .assert_redirect_back_with_errors(&["team_id"]);
    assert!(
        User::first_where(User::email.eq("nina@exemple.com")).await?.is_none(),
        "rien n'est créé"
    );

    app.post("/admin/users")
        .acting_as(&inviter)
        .from("/admin/users")
        .inertia(body(ventes.id))
        .await
        .assert_redirect_to("/admin/users");
    let nina = User::first_where(User::email.eq("nina@exemple.com"))
        .await?
        .expect("invitée");
    assert_eq!(teams_of(&nina).await?, [ventes.id]);
    Ok(())
}
