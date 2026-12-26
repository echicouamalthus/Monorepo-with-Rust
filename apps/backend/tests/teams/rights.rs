//! Droits hérités des équipes (RG-07, D-123) : rôles par défaut des équipes actives, portée la
//! plus large, jamais de super administrateur hérité, `rbac.assign` pour donner un rôle par
//! une équipe.

use app::modules::auth::authz::{grants_for, user_reach};
use app::modules::auth::{Role, RoleCapability, User};
use app::modules::core::authz::Reach;
use app::modules::teams::models::{Team, TeamMember};
use app::testing::InertiaVisit;
use laravel::model::create;
use laravel::testing::prelude::*;

/// Un rôle ordinaire qui donne l'accès à la liste des utilisateurs.
async fn viewer_role() -> laravel::Result<Role> {
    let role = Role::named("lecteur", "Lecteur", false).await?;
    RoleCapability::grant(&role, &["admin.access", "users.view"]).await?;
    Ok(role)
}

async fn team_with(role: Option<&Role>, name: &str) -> laravel::Result<Team> {
    create!(Team {
        name,
        default_role_id: role.map(|role| role.id),
    })
    .await
}

async fn join(team: &Team, user: &User) -> laravel::Result<()> {
    create!(TeamMember {
        team_id: team.id,
        user_id: user.id,
        is_lead: false,
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn a_member_inherits_the_default_role_of_an_active_team(app: Application) -> laravel::Result<()> {
    let role = viewer_role().await?;
    let team = team_with(Some(&role), "Support").await?;
    let member = User::factory().create().await?;

    app.get("/admin/users").acting_as(&member).await.assert_forbidden();
    join(&team, &member).await?;
    app.get("/admin/users").acting_as(&member).await.assert_ok();

    Team::query()
        .filter(Team::id.eq(team.id))
        .update()
        .active(false)
        .await?;
    app.get("/admin/users").acting_as(&member).await.assert_forbidden();

    Team::query().filter(Team::id.eq(team.id)).update().active(true).await?;
    TeamMember::query()
        .filter(TeamMember::team_id.eq(team.id))
        .delete()
        .await?;
    app.get("/admin/users").acting_as(&member).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_widest_scope_wins_and_super_is_never_inherited(_app: Application) -> laravel::Result<()> {
    let narrow = Role::named("equipe", "Équipe", false).await?;
    RoleCapability::grant(&narrow, &["users.view"]).await?;
    RoleCapability::query()
        .filter(RoleCapability::role_id.eq(narrow.id))
        .update()
        .scope("team")
        .await?;
    let wide = Role::named("tous", "Tous", false).await?;
    RoleCapability::grant(&wide, &["users.view"]).await?;
    let supreme = Role::named("super", "Super", true).await?;

    let teammate = User::factory().create().await?;
    let narrowed = User::factory().create().await?;
    narrowed.roles().attach(&narrow).await?;
    let team = team_with(None, "Ventes").await?;
    join(&team, &narrowed).await?;
    join(&team, &teammate).await?;
    let mut expected = vec![narrowed.id, teammate.id];
    expected.sort_unstable();
    assert_eq!(
        user_reach(&narrowed, "users.view").await?,
        Reach::Only(expected),
        "portée Équipe"
    );

    let widened = User::factory().create().await?;
    widened.roles().attach(&narrow).await?;
    join(&team_with(Some(&wide), "Direction").await?, &widened).await?;
    assert_eq!(
        user_reach(&widened, "users.view").await?,
        Reach::All,
        "le rôle hérité élargit"
    );

    let inheritor = User::factory().create().await?;
    join(&team_with(Some(&supreme), "Racine").await?, &inheritor).await?;
    let grants = grants_for(&inheritor).await?;
    assert!(!grants.is_super, "un rôle super hérité ne donne rien");
    assert!(!grants.allows("users.view"));
    Ok(())
}

#[laravel::test]
async fn giving_a_role_through_a_team_needs_rbac_assign(app: Application) -> laravel::Result<()> {
    let role = viewer_role().await?;
    let manager = User::factory()
        .with_role(
            "chef",
            &[
                "admin.access",
                "teams.view",
                "teams.create",
                "teams.update",
                "teams.manage_members",
            ],
        )
        .create()
        .await?;
    let newcomer = User::factory().create().await?;

    app.post("/admin/teams")
        .acting_as(&manager)
        .from("/admin/teams")
        .inertia(json!({ "name": "Support", "default_role_id": role.id }))
        .await
        .assert_redirect_back_with_errors(&["default_role_id"]);

    let with_role = team_with(Some(&role), "Finance").await?;
    app.post(format!("/admin/teams/{}/members", with_role.id))
        .acting_as(&manager)
        .from(&format!("/admin/teams/{}", with_role.id))
        .inertia(json!({ "user_ids": [newcomer.id] }))
        .await
        .assert_redirect_back_with_errors(&["user_ids"]);
    assert!(with_role.members().await?.is_empty());

    let without_role = team_with(None, "Technique").await?;
    app.post(format!("/admin/teams/{}/members", without_role.id))
        .acting_as(&manager)
        .from(&format!("/admin/teams/{}", without_role.id))
        .inertia(json!({ "user_ids": [newcomer.id] }))
        .await
        .assert_redirect();
    app.put(format!("/admin/teams/{}", without_role.id))
        .acting_as(&manager)
        .from(&format!("/admin/teams/{}", without_role.id))
        .inertia(json!({ "name": "Technique", "default_role_id": role.id }))
        .await
        .assert_redirect_back_with_errors(&["default_role_id"]);
    assert_eq!(without_role.members().await?.len(), 1);
    Ok(())
}
