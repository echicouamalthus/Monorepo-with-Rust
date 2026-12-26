use app::modules::auth::User;
use app::modules::blog::models::{Author, Category, Post, Tag};
use app::testing::{InertiaVisit, assert_module_page};
use laravel::model::create;
use laravel::testing::prelude::*;

const EDITOR: &[&str] = &[
    "admin.access",
    "blog.write",
    "blog.publish",
    "blog.delete",
    "blog.taxonomy",
];

#[laravel::test]
async fn categories_and_tags_need_blog_taxonomy(app: Application) -> laravel::Result<()> {
    let writer = User::factory()
        .with_role("writer", &["admin.access", "blog.write"])
        .create()
        .await?;
    let editor = User::factory().with_role("editor", EDITOR).create().await?;

    for kind in ["categories", "tags"] {
        app.get(format!("/admin/blog/{kind}"))
            .acting_as(&writer)
            .await
            .assert_forbidden();
        app.post(format!("/admin/blog/{kind}"))
            .acting_as(&writer)
            .inertia(json!({ "name": "Interdit" }))
            .await
            .assert_forbidden();

        let page = app
            .get(format!("/admin/blog/{kind}"))
            .acting_as(&editor)
            .await
            .assert_ok()
            .assert_inertia();
        assert_module_page(&page, "blog/taxonomy");
        page.equals("kind", json!(kind));

        app.post(format!("/admin/blog/{kind}"))
            .acting_as(&editor)
            .inertia(json!({ "name": "Événements" }))
            .await
            .assert_redirect_to(format!("/admin/blog/{kind}"));
        app.post(format!("/admin/blog/{kind}"))
            .acting_as(&editor)
            .from(&format!("/admin/blog/{kind}"))
            .inertia(json!({ "name": "" }))
            .await
            .assert_invalid_messages(&[("name", "core.validation.required")]);
    }

    let category = Category::first_where(Category::slug.eq("evenements"))
        .await?
        .expect("catégorie");
    let tag = Tag::first_where(Tag::slug.eq("evenements")).await?.expect("tag");
    let post = create!(Post::factory() { category_id: category.id }).await?;
    post.tags().attach(&tag).await?;

    app.delete(format!("/admin/blog/categories/{}", category.id))
        .acting_as(&editor)
        .await
        .assert_redirect_to("/admin/blog/categories");
    app.delete(format!("/admin/blog/tags/{}", tag.id))
        .acting_as(&editor)
        .await
        .assert_redirect_to("/admin/blog/tags");

    let post = Post::find(post.id).await?.expect("l'article reste");
    assert_eq!(post.category_id, None);
    assert_eq!(post.tags().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn authors_are_managed_apart_from_accounts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().with_role("editor", EDITOR).create().await?;
    let account = User::factory().create().await?;

    let page = app
        .get("/admin/blog/authors/create")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "blog/authors/create");

    // Un auteur invité, sans compte, puis un auteur relié à un compte.
    app.post("/admin/blog/authors")
        .acting_as(&editor)
        .inertia(json!({ "name": "Invitée Spéciale", "bio": "", "user_id": null }))
        .await
        .assert_redirect_to("/admin/blog/authors");
    app.post("/admin/blog/authors")
        .acting_as(&editor)
        .inertia(json!({ "name": "Plume", "bio": "Écrit des choses.", "user_id": account.id }))
        .await
        .assert_redirect_to("/admin/blog/authors");

    let guest = Author::first_where(Author::slug.eq("invitee-speciale"))
        .await?
        .expect("invitée");
    assert_eq!(guest.user_id, None);
    let linked = Author::first_where(Author::user_id.eq(account.id))
        .await?
        .expect("relié");

    app.post("/admin/blog/authors")
        .acting_as(&editor)
        .from("/admin/blog/authors/create")
        .inertia(json!({ "name": "Doublon", "user_id": account.id }))
        .await
        .assert_invalid_messages(&[("user_id", "blog.author.user_taken")]);

    let page = app
        .get("/admin/blog/authors")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "blog/authors/index");
    page.has_count("authors", 2);

    app.put(format!("/admin/blog/authors/{}", linked.id))
        .acting_as(&editor)
        .inertia(json!({ "name": "Plume", "bio": "", "user_id": account.id }))
        .await
        .assert_redirect_to("/admin/blog/authors");

    create!(Post::factory() { author: &linked }).await?;
    app.delete(format!("/admin/blog/authors/{}", linked.id))
        .acting_as(&editor)
        .await
        .assert_forbidden();
    app.delete(format!("/admin/blog/authors/{}", guest.id))
        .acting_as(&editor)
        .await
        .assert_redirect_to("/admin/blog/authors");
    assert!(Author::find(guest.id).await?.is_none());
    Ok(())
}
