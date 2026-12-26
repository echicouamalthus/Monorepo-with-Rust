use laravel::db::seeder;
use laravel::model::create;

use crate::modules::auth::{Role, RoleCapability, User};
use crate::modules::blog::models::{Author, Category, Post, Tag};

/// Rôles Rédacteur et Éditeur, leurs comptes (mot de passe : `password`) et leurs profils
/// d'auteur, quelques catégories et tags, un article publié et un brouillon.
/// Peut être relancé : rien n'est recréé s'il existe déjà.
#[seeder]
pub async fn blog_demo() -> laravel::Result<()> {
    let writer = Role::named("writer", "Rédacteur", false).await?;
    RoleCapability::grant(&writer, &["admin.access", "blog.write"]).await?;
    let editor = Role::named("editor", "Éditeur", false).await?;
    RoleCapability::grant(
        &editor,
        &[
            "admin.access",
            "blog.write",
            "blog.publish",
            "blog.delete",
            "blog.taxonomy",
        ],
    )
    .await?;

    let mut authors = Vec::new();
    for (name, email, slug, role) in [
        ("Rédacteur", "redacteur@example.com", "redacteur", &writer),
        ("Éditeur", "editeur@example.com", "editeur", &editor),
    ] {
        let user = match User::first_where(User::email.eq(email)).await? {
            Some(user) => user,
            None => {
                let (first_name, last_name) = (name, "Démo");
                let full_name = User::full_name(first_name, last_name);
                let user = create!(User::factory() { name: full_name, first_name, last_name, email }).await?;
                user.roles().attach(role).await?;
                user
            }
        };
        let author = match Author::of(&user).await? {
            Some(author) => author,
            None => {
                create!(Author {
                    user_id: user.id,
                    name,
                    slug
                })
                .await?
            }
        };
        authors.push(author);
    }

    let mut categories = Vec::new();
    for (name, slug) in [("Actualités", "actualites"), ("Tutoriels", "tutoriels")] {
        categories.push(Category::first_or_create(Category::slug.eq(slug), create!(Category { name, slug })).await?);
    }
    let mut tags = Vec::new();
    for (name, slug) in [("Rust", "rust"), ("Laravel", "laravel"), ("React", "react")] {
        tags.push(Tag::first_or_create(Tag::slug.eq(slug), create!(Tag { name, slug })).await?);
    }

    if !Post::query().exists().await? {
        let published = create!(Post {
            author_id: authors[1].id,
            category_id: categories[0].id,
            title: "Bienvenue sur le blog",
            slug: "bienvenue-sur-le-blog",
            summary: "Le premier article, publié par l'éditeur.",
            content: "<h2>Bonjour</h2><p>Ce blog est le premier module métier de l'application.</p>",
            published_at: laravel::now(),
        })
        .await?;
        published.tags().sync([tags[0].id, tags[1].id]).await?;

        create!(Post {
            author_id: authors[0].id,
            category_id: categories[1].id,
            title: "Brouillon du rédacteur",
            slug: "brouillon-du-redacteur",
            content: "<p>Pas encore publié : seul son auteur et les éditeurs le voient.</p>",
        })
        .await?;
    }

    Ok(())
}
