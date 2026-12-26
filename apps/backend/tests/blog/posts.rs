use app::modules::auth::{Role, User};
use app::modules::blog::events::PostPublished;
use app::modules::blog::listeners::log_post_published;
use app::modules::blog::models::{Author, Post, Tag};
use app::testing::{InertiaVisit, assert_module_page};
use laravel::event;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

const WRITER: &[&str] = &["admin.access", "blog.write"];
const EDITOR: &[&str] = &[
    "admin.access",
    "blog.write",
    "blog.publish",
    "blog.delete",
    "blog.taxonomy",
];

async fn writer() -> laravel::Result<(User, Author)> {
    let user = User::factory().with_role("writer", WRITER).create().await?;
    let author = create!(Author::factory() { user_id: user.id }).await?;
    Ok((user, author))
}

async fn editor() -> laravel::Result<(User, Author)> {
    let user = User::factory().with_role("editor", EDITOR).create().await?;
    let author = create!(Author::factory() { user_id: user.id }).await?;
    Ok((user, author))
}

fn draft_body(title: &str) -> serde_json::Value {
    json!({ "title": title, "summary": "", "content": "<p>Bonjour</p>", "author_id": null, "category_id": null, "tag_ids": [], "cover_path": null })
}

#[laravel::test]
async fn the_list_needs_a_blog_right_and_tells_what_each_row_allows(app: Application) -> laravel::Result<()> {
    let member = User::factory()
        .with_role(Role::MEMBER, &["admin.access"])
        .create()
        .await?;
    let (writer, mine) = writer().await?;
    let other = Author::factory().create().await?;
    create!(Post::factory() { author: &mine, title: "Le mien" }).await?;
    create!(Post::factory() { author: &other, title: "L'autre" }).await?;

    app.get("/admin/blog/posts").acting_as(&member).await.assert_forbidden();

    let page = app
        .get("/admin/blog/posts?search=mien")
        .acting_as(&writer)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "blog/posts/index");
    page.has_count("posts.data", 1)
        .equals(
            "posts.data.0.can",
            json!({ "update": true, "publish": false, "delete": false }),
        )
        .equals("status", json!("all"))
        .has_count("status_options", 3)
        .equals(
            "status_options.1",
            json!({ "value": "draft", "label": "blog.post.status_draft" }),
        );

    app.get("/admin/blog/posts?search=autre")
        .acting_as(&writer)
        .await
        .assert_inertia()
        .equals("posts.data.0.can.update", json!(false));
    Ok(())
}

#[laravel::test]
async fn a_writer_creates_a_clean_draft_under_their_own_author(app: Application) -> laravel::Result<()> {
    let (writer, author) = writer().await?;
    let rust = create!(Tag {
        name: "Rust",
        slug: "rust"
    })
    .await?;

    let page = app
        .get("/admin/blog/posts/create")
        .acting_as(&writer)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "blog/posts/create");

    app.post("/admin/blog/posts")
        .acting_as(&writer)
        .inertia(json!({
            "title": "Été à Paris",
            "summary": "Un résumé",
            "content": r#"<p onclick="x()">Texte<script>alert(1)</script></p><img src="https://evil.test/a.png">"#,
            "author_id": null,
            "category_id": null,
            "tag_ids": [rust.id],
            "cover_path": "blog/cover.png",
        }))
        .await
        .assert_redirect_to("/admin/blog/posts");

    let post = Post::first_where(Post::author_id.eq(author.id))
        .await?
        .expect("article créé");
    assert_eq!(post.slug, "ete-a-paris");
    assert_eq!(post.content, "<p>Texte</p><img>");
    assert_eq!(post.cover_path.as_deref(), Some("blog/cover.png"));
    assert!(!post.is_published(), "un nouvel article est un brouillon");
    assert_eq!(post.tags().count().await?, 1);

    app.post("/admin/blog/posts")
        .acting_as(&writer)
        .inertia(draft_body("Été à Paris"))
        .await
        .assert_redirect_to("/admin/blog/posts");
    assert!(Post::first_where(Post::slug.eq("ete-a-paris-2")).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn validation_messages_are_in_french(app: Application) -> laravel::Result<()> {
    let (writer, _) = writer().await?;
    let other = Author::factory().create().await?;

    app.post("/admin/blog/posts")
        .acting_as(&writer)
        .from("/admin/blog/posts/create")
        .inertia(json!({ "title": "", "content": "<p><br></p>", "author_id": other.id, "tag_ids": [], "cover_path": "../.env" }))
        .await
        .assert_redirect_to("/admin/blog/posts/create")
        .assert_invalid_messages(&[("title", "core.validation.required")]);

    app.post("/admin/blog/posts")
        .acting_as(&writer)
        .from("/admin/blog/posts/create")
        .inertia(json!({ "title": "Vide", "content": "<p><br></p>", "tag_ids": [] }))
        .await
        .assert_invalid_messages(&[("content", "core.validation.required")]);

    app.post("/admin/blog/posts")
        .acting_as(&writer)
        .from("/admin/blog/posts/create")
        .inertia(json!({ "title": "Signé par un autre", "content": "<p>x</p>", "author_id": other.id, "tag_ids": [] }))
        .await
        .assert_invalid_messages(&[("author_id", "blog.post.author_forbidden")]);

    app.post("/admin/blog/posts")
        .acting_as(&writer)
        .from("/admin/blog/posts/create")
        .inertia(json!({ "title": "Couverture", "content": "<p>x</p>", "tag_ids": [], "cover_path": "../.env" }))
        .await
        .assert_invalid(&["cover_path"]);

    assert!(!Post::query().exists().await?);
    Ok(())
}

#[laravel::test]
async fn a_writer_without_an_author_profile_cannot_write(app: Application) -> laravel::Result<()> {
    let writer = User::factory().with_role("writer", WRITER).create().await?;

    app.post("/admin/blog/posts")
        .acting_as(&writer)
        .from("/admin/blog/posts/create")
        .inertia(draft_body("Sans profil"))
        .await
        .assert_invalid(&["author_id"]);
    Ok(())
}

/// Choix A : le rédacteur modifie ses brouillons ; un article publié, seul l'éditeur.
#[laravel::test]
async fn only_an_editor_changes_a_published_post(app: Application) -> laravel::Result<()> {
    let (writer, mine) = writer().await?;
    let (editor, _) = editor().await?;
    let other = Author::factory().create().await?;
    let my_draft = create!(Post::factory() { author: &mine }).await?;
    let my_published = create!(Post::factory() { author: &mine, published_at: laravel::now() }).await?;
    let their_draft = create!(Post::factory() { author: &other }).await?;

    app.get(format!("/admin/blog/posts/{}/edit", my_draft.id))
        .acting_as(&writer)
        .await
        .assert_ok();
    app.put(format!("/admin/blog/posts/{}", my_draft.id))
        .acting_as(&writer)
        .inertia(draft_body("Titre corrigé"))
        .await
        .assert_redirect_to("/admin/blog/posts");
    let reloaded = Post::find(my_draft.id).await?.expect("article");
    assert_eq!(reloaded.title, "Titre corrigé");
    assert_eq!(reloaded.slug, my_draft.slug, "le slug ne change pas");

    for post in [&my_published, &their_draft] {
        app.get(format!("/admin/blog/posts/{}/edit", post.id))
            .acting_as(&writer)
            .await
            .assert_forbidden();
        app.put(format!("/admin/blog/posts/{}", post.id))
            .acting_as(&writer)
            .inertia(draft_body("Piraté"))
            .await
            .assert_forbidden();
    }

    let page = app
        .get(format!("/admin/blog/posts/{}/edit", my_published.id))
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia();
    assert_module_page(&page, "blog/posts/edit");
    app.put(format!("/admin/blog/posts/{}", my_published.id))
        .acting_as(&editor)
        .inertia(draft_body("Corrigé par l'éditeur"))
        .await
        .assert_redirect_to("/admin/blog/posts");
    let reloaded = Post::find(my_published.id).await?.expect("article");
    assert_eq!(reloaded.title, "Corrigé par l'éditeur");
    assert_eq!(reloaded.author_id, mine.id, "l'auteur reste celui de l'article");
    Ok(())
}

#[laravel::test]
async fn publishing_dispatches_post_published(app: Application) -> laravel::Result<()> {
    let (writer, mine) = writer().await?;
    let (editor, _) = editor().await?;
    let draft = create!(Post::factory() { author: &mine, title: "À publier" }).await?;
    let events = event::fake();

    app.post(format!("/admin/blog/posts/{}/publication", draft.id))
        .acting_as(&writer)
        .await
        .assert_forbidden();
    events.assert_nothing_dispatched();

    app.post(format!("/admin/blog/posts/{}/publication", draft.id))
        .acting_as(&editor)
        .from("/admin/blog/posts")
        .await
        .assert_redirect_to("/admin/blog/posts");
    assert!(Post::find(draft.id).await?.expect("article").is_published());
    events.assert_dispatched_where::<PostPublished>(|event| {
        event.post_id == draft.id
            && event.author_id == mine.id
            && event.published_by == editor.id
            && event.title == "À publier"
    });

    // Publier deux fois ne réémet rien.
    app.post(format!("/admin/blog/posts/{}/publication", draft.id))
        .acting_as(&editor)
        .await
        .assert_redirect();
    events.assert_dispatched_times::<PostPublished>(1);

    app.delete(format!("/admin/blog/posts/{}/publication", draft.id))
        .acting_as(&editor)
        .await
        .assert_redirect();
    assert!(!Post::find(draft.id).await?.expect("article").is_published());
    Ok(())
}

#[laravel::test]
async fn the_post_published_listener_runs(app: Application) -> laravel::Result<()> {
    app.listener(
        log_post_published,
        PostPublished {
            post_id: 1,
            author_id: 2,
            title: "Test".into(),
            published_by: 3,
        },
    )
    .await
}

#[laravel::test]
async fn deleting_needs_blog_delete(app: Application) -> laravel::Result<()> {
    let (writer, mine) = writer().await?;
    let (editor, _) = editor().await?;
    let post = create!(Post::factory() { author: &mine }).await?;

    app.delete(format!("/admin/blog/posts/{}", post.id))
        .acting_as(&writer)
        .await
        .assert_forbidden();
    app.delete(format!("/admin/blog/posts/{}", post.id))
        .acting_as(&editor)
        .await
        .assert_redirect_to("/admin/blog/posts");
    assert!(Post::find(post.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn images_are_stored_on_the_public_disk(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let (writer, _) = writer().await?;
    let member = User::factory()
        .with_role(Role::MEMBER, &["admin.access"])
        .create()
        .await?;

    let response = app
        .post("/admin/blog/images")
        .acting_as(&writer)
        .header("accept", "application/json")
        .attach("image", Attachment::fake_image("photo.png", 64, 48))
        .await;
    let body: serde_json::Value = response.assert_ok().json();
    let path = body["path"].as_str().expect("path");
    assert!(path.starts_with("blog/") && path.ends_with(".png"), "{path}");
    assert_eq!(body["url"], format!("/storage/{path}"));
    disk.assert_exists(path).await;

    app.post("/admin/blog/images")
        .acting_as(&writer)
        .header("accept", "application/json")
        .attach("image", Attachment::fake("notes.pdf", 10))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("image", "blog.image.invalid")]);

    app.post("/admin/blog/images")
        .acting_as(&member)
        .header("accept", "application/json")
        .attach("image", Attachment::fake_image("photo.png", 64, 48))
        .await
        .assert_forbidden();
    Ok(())
}
