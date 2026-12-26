//! Icônes des équipes (D-122) : recherche Lucide sur Iconify par le serveur, dessin nettoyé et
//! copié en base. Iconify est toujours simulé : aucun test ne sort sur Internet.

use app::modules::auth::User;
use app::modules::teams::models::Team;
use app::testing::InertiaVisit;
use laravel::http::client;
use laravel::testing::prelude::*;

const SEARCH: &str = "api.iconify.design/search*";
const DRAWINGS: &str = "api.iconify.design/lucide.json*";

async fn admin() -> laravel::Result<User> {
    User::factory()
        .with_role(
            "teams-admin",
            &["admin.access", "teams.view", "teams.create", "teams.update"],
        )
        .create()
        .await
}

fn drawings() -> serde_json::Value {
    json!({
        "prefix": "lucide",
        "width": 24,
        "height": 24,
        "icons": {
            "store": { "body": "<path fill=\"none\" stroke=\"currentColor\" d=\"M15 21v-5\"/>" },
            "evil": { "body": "<path d=\"M0 0\" onload=\"alert(1)\"/>" },
        },
    })
}

#[laravel::test]
async fn a_short_search_gives_the_suggestions_without_calling_iconify(app: Application) -> laravel::Result<()> {
    let iconify = client::fake();
    let admin = admin().await?;
    let viewer = User::factory()
        .with_role("lecteur", &["admin.access", "teams.view"])
        .create()
        .await?;

    app.get("/admin/teams/icons?q=c")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    let body: serde_json::Value = app
        .get("/admin/teams/icons?q=c")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(body["available"], json!(true));
    assert_eq!(body["icons"].as_array().map(Vec::len), Some(20));
    assert_eq!(body["icons"][0]["name"], json!("lucide:crown"));
    iconify.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn a_search_returns_cleaned_lucide_drawings(app: Application) -> laravel::Result<()> {
    let iconify = client::fake()
        .with(SEARCH, json!({ "icons": ["lucide:store", "lucide:evil", "mdi:cart"] }))
        .with(DRAWINGS, drawings());
    let admin = admin().await?;

    let body: serde_json::Value = app
        .get("/admin/teams/icons?q=store")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(body["available"], json!(true));
    let names: Vec<&str> = body["icons"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|icon| icon["name"].as_str())
        .collect();
    assert_eq!(
        names,
        ["lucide:store"],
        "le dessin piégé et les autres bibliothèques sont écartés"
    );
    assert!(!body["icons"][0]["svg"].as_str().unwrap().contains("onload"));
    iconify.assert_sent(|request| {
        request.url().contains("query=store")
            && request.url().contains("prefix=lucide")
            && request.header("cookie").is_none()
    });
    Ok(())
}

#[laravel::test]
async fn without_iconify_the_search_is_unavailable_and_the_suggestions_stay(app: Application) -> laravel::Result<()> {
    let _iconify = client::fake().with("api.iconify.design/*", client::failed_connection());
    let admin = admin().await?;

    let body: serde_json::Value = app
        .get("/admin/teams/icons?q=school")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(body["available"], json!(false));
    assert_eq!(body["icons"].as_array().map(Vec::len), Some(20));
    Ok(())
}

#[laravel::test]
async fn the_chosen_icon_is_read_again_from_iconify_and_stored(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    {
        let _iconify = client::fake().with("api.iconify.design/*", client::failed_connection());
        app.post("/admin/teams")
            .acting_as(&admin)
            .from("/admin/teams")
            .inertia(json!({ "name": "Ventes", "icon": "lucide:store" }))
            .await
            .assert_redirect_back_with_errors(&["icon"]);
    }

    let iconify = client::fake().with(DRAWINGS, drawings());
    app.post("/admin/teams")
        .acting_as(&admin)
        .from("/admin/teams")
        .inertia(json!({ "name": "Ventes", "icon": "lucide:store" }))
        .await
        .assert_redirect();
    let team = Team::first_where(Team::name.eq("Ventes")).await?.expect("équipe");
    assert_eq!(team.icon.as_deref(), Some("lucide:store"));
    let svg = team.icon_svg.clone().expect("dessin stocké");
    assert!(svg.contains(r#"<path fill="none" stroke="currentColor" d="M15 21v-5"/>"#));
    iconify.assert_sent_count(1);

    app.post("/admin/teams")
        .acting_as(&admin)
        .from("/admin/teams")
        .inertia(json!({ "name": "Piège", "icon": "lucide:evil" }))
        .await
        .assert_redirect_back_with_errors(&["icon"]);

    drop(iconify);
    let iconify = client::fake();
    app.put(format!("/admin/teams/{}", team.id))
        .acting_as(&admin)
        .from(&format!("/admin/teams/{}", team.id))
        .inertia(json!({ "name": "Ventes et achats", "icon": "lucide:store" }))
        .await
        .assert_redirect();
    iconify.assert_nothing_sent();
    let team = Team::find(team.id).await?.expect("équipe");
    assert_eq!(
        team.icon_svg,
        Some(svg),
        "une icône inchangée garde son dessin, sans appel"
    );
    Ok(())
}
