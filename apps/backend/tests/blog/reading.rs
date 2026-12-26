use app::modules::auth::{Role, User};
use app::modules::blog::database::seeders::blog_demo;
use app::modules::blog::models::{Author, Post};
use app::testing::assert_module_page;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn readers_only_see_published_posts(app: Application) -> laravel::Result<()> {
    let reader = User::factory().with_role(Role::MEMBER, &[]).create().await?;
    let author = Author::factory().create().await?;
    let published =
        create!(Post::factory() { author: &author, title: "En ligne", slug: "en-ligne", published_at: laravel::now() })
            .await?;
    create!(Post::factory() { author: &author, title: "Brouillon", slug: "brouillon" }).await?;

    app.get("/blog").await.assert_redirect_to("/login");

    let page = app.get("/blog").acting_as(&reader).await.assert_ok().assert_inertia();
    assert_module_page(&page, "blog/articles/index");
    page.has_count("posts.data", 1)
        .equals("posts.data.0.title", json!("En ligne"));

    let page = app
        .get(format!("/blog/{}", published.slug))
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "blog/articles/show");
    page.equals("post.title", json!("En ligne"));

    app.get("/blog/brouillon").acting_as(&reader).await.assert_not_found();
    app.get("/blog/inconnu").acting_as(&reader).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_blog_seeder_can_run_twice(app: Application) -> laravel::Result<()> {
    let _ = &app;
    blog_demo().await?;
    blog_demo().await?;

    assert_eq!(Post::query().count().await?, 2);
    assert_eq!(Author::query().count().await?, 2);
    let writer = User::first_where(User::email.eq("redacteur@example.com"))
        .await?
        .expect("rédacteur");
    assert!(Author::of(&writer).await?.is_some());
    Ok(())
}
