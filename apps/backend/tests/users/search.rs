use app::modules::auth::{Role, User, UserStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_palette_finds_people_by_name_or_email(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    let zoe = create!(User::factory() { name: "Zoé Martin", email: "zoe@example.com" }).await?;
    create!(User::factory() { name: "Yann", email: "yann.martin@example.com" }).await?;

    let response = app.get("/admin/users/lookup?q=martin").acting_as(&admin).await;
    let hits = response.assert_ok().json();
    let names: Vec<&str> = hits
        .as_array()
        .expect("liste")
        .iter()
        .map(|hit| hit["name"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(names, ["Yann", "Zoé Martin"]);
    assert_eq!(hits[1]["href"], json!(format!("/admin/users/{}", zoe.id)));
    assert_eq!(hits[1]["status_label"], json!("users.status.active"));

    // Une seule lettre ne lance pas de recherche.
    app.get("/admin/users/lookup?q=m")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json(json!([]));
    Ok(())
}

#[laravel::test]
async fn people_stay_hidden_without_the_right_to_see_accounts(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    app.get("/admin/users/lookup?q=ad")
        .acting_as(&member)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_shared_search_keeps_only_what_the_user_may_open(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    let page = app.get("/admin/users").acting_as(&admin).await;
    page.assert_inertia()
        .equals("palette.people", json!("/admin/users/lookup"))
        .equals("palette.entries.0.label", json!("users.search.suspend"))
        .equals("notifications.0.unread", json!(true));

    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    app.get("/app")
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("palette.people", json!(null))
        .equals("notifications", json!([]));
    Ok(())
}

#[laravel::test]
async fn the_palette_also_finds_people_by_status(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;
    create!(User::factory() { name: "Nadia Yao", status: UserStatus::Suspended }).await?;

    let hits = app
        .get("/admin/users/lookup?q=susp")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(hits[0]["name"], json!("Nadia Yao"));
    assert_eq!(hits.as_array().map(Vec::len), Some(1));
    Ok(())
}
