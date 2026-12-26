//! La coque (T1-01) : la barre latérale envoyée dans `navigation` (D-096) et le thème (D-037).

use app::modules::auth::{Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_gets_every_module_in_the_bar_with_all_their_tabs(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("navigation.home", json!("/admin"))
        // L'ordre de la maquette (S20) : Utilisateurs, Rôles, Audit, Paramètres, puis le reste.
        .equals("navigation.bar.0.module", json!("users"))
        .equals("navigation.bar.0.route", json!("/admin/users"))
        .has_count("navigation.bar.0.tabs", 3)
        .equals("navigation.bar.0.tabs.1.route", json!("/admin/teams"))
        .equals("navigation.bar.0.tabs.1.soon", json!(false))
        .equals("navigation.bar.1.module", json!("roles"))
        .equals("navigation.bar.1.route", json!("/admin/roles"))
        .equals("navigation.bar.2.module", json!("audit"))
        .equals("navigation.bar.2.soon", json!(false))
        .equals("navigation.bar.3.module", json!("settings"))
        .equals("navigation.bar.4.module", json!("blog"))
        .has_count("navigation.bar.4.tabs", 5)
        .has_count("navigation.others", 0);
    Ok(())
}

#[laravel::test]
async fn a_member_sees_only_what_their_rights_allow(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    app.get("/app")
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("navigation.home", json!("/app"))
        .has_count("navigation.bar", 1)
        .equals("navigation.bar.0.module", json!("blog"))
        .equals(
            "navigation.bar.0.tabs",
            json!([{ "label": "blog.nav.articles", "route": "/blog", "soon": false }]),
        );
    Ok(())
}

// couvre: CA-30 (retirer un droit retire l'entrée du menu, sans changer le front ; la partie
// « liste en dur refusée » est testée dans scripts/statiques.test.ts)
#[laravel::test]
async fn a_tab_needs_every_right_of_its_admin_page(app: Application) -> laravel::Result<()> {
    let viewer = User::factory()
        .with_role("viewer", &["admin.access", "users.view"])
        .create()
        .await?;
    let editor = User::factory()
        .with_role("editor", &["admin.access", "blog.publish"])
        .create()
        .await?;

    app.get("/admin").acting_as(&viewer).await.assert_inertia().equals(
        "navigation.bar.0.tabs",
        // Les équipes (S30) demandent `teams.view`.
        json!([{ "label": "users.nav.users", "route": "/admin/users", "soon": false }]),
    );
    app.get("/admin")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("navigation.bar", 2)
        .equals("navigation.bar.0.module", json!("settings"))
        .equals("navigation.bar.1.tabs.1.route", json!("/admin/blog/posts"));
    Ok(())
}

#[laravel::test]
async fn a_guest_gets_an_empty_navigation(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("navigation", json!({ "home": "", "bar": [], "others": [] }));
}

#[laravel::test]
async fn the_theme_is_dark_by_default_and_follows_the_cookie(app: Application) {
    app.get("/").await.assert_inertia().equals("theme", json!("dark"));
    app.get("/")
        .cookie("theme", "light")
        .await
        .assert_inertia()
        .equals("theme", json!("light"));
    app.get("/")
        .cookie("theme", "rose")
        .await
        .assert_inertia()
        .equals("theme", json!("dark"));
}

#[laravel::test]
async fn choosing_a_theme_stores_it_in_a_cookie(app: Application) -> laravel::Result<()> {
    let member = User::factory().with_role(Role::MEMBER, &[]).create().await?;

    app.put("/preferences/theme")
        .acting_as(&member)
        .from("/app")
        .form([("theme", "light")])
        .await
        .assert_redirect_to("/app")
        .assert_cookie("theme", "light");
    app.put("/preferences/theme")
        .acting_as(&member)
        .from("/app")
        .form([("theme", "rose")])
        .await
        .assert_redirect_back_with_errors(&["theme"]);
    app.put("/preferences/theme")
        .form([("theme", "light")])
        .await
        .assert_redirect_to("/login");
    Ok(())
}
