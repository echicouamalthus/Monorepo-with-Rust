use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::blog::actions::{create_post, delete_post, update_post};
use crate::modules::blog::audit;
use crate::modules::blog::contracts::{
    PostFormOptions, PostsCreateProps, PostsEditProps, PostsIndexProps, StatusOption,
};
use crate::modules::blog::models::{Author, Category, Post, Tag};
use crate::modules::blog::policies::{BlogRights, PostPolicy};
use crate::modules::blog::queries::list_posts;
use crate::modules::blog::transformers::{post_transformer, taxonomy_transformer};
use crate::modules::blog::validators::{PostFilters, StorePost, UpdatePost};
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;

const INDEX: &str = "/admin/blog/posts";

/// Le filtre de statut : valeur (`PostFilters::status`) et clé de son libellé.
const STATUSES: [(&str, &str); 3] = [
    ("all", "blog.post.status_all"),
    ("draft", "blog.post.status_draft"),
    ("published", "blog.post.status_published"),
];

/// `GET /admin/blog/posts`
pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(filters): Query<PostFilters>,
) -> laravel::Result<Page> {
    me.authorize(PostPolicy::view_any, ()).await?;

    let rights = BlogRights::of(&me).await?;
    let posts = list_posts::handle(filters.search.as_deref(), filters.status.as_deref()).await?;

    Ok(contracts::render(PostsIndexProps {
        posts: post_transformer::to_page(&posts, &rights),
        search: filters.search,
        status: filters.status.unwrap_or_else(|| STATUSES[0].0.to_owned()),
        status_options: STATUSES
            .iter()
            .map(|(value, label)| StatusOption {
                value: (*value).to_owned(),
                label: (*label).to_owned(),
            })
            .collect(),
    }))
}

/// `GET /admin/blog/posts/create`
pub async fn create(Authenticated(me): Authenticated<User>) -> laravel::Result<Page> {
    me.authorize(PostPolicy::create, ()).await?;

    let rights = BlogRights::of(&me).await?;
    Ok(contracts::render(PostsCreateProps {
        options: form_options().await?,
        can_choose_author: rights.publish,
    }))
}

/// `POST /admin/blog/posts`
pub async fn store(Authenticated(me): Authenticated<User>, form: ValidRequest<StorePost>) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let post = create_post::handle(&me, input).await?;
    audit::record(
        &request,
        &me,
        "post.created",
        "post",
        post.id,
        json!({ "title": post.title }),
    )
    .await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.post.draft_created", &[("title", &post.title)])))
}

/// `GET /admin/blog/posts/{post}/edit`
pub async fn edit(Authenticated(me): Authenticated<User>, post: Post) -> laravel::Result<Page> {
    me.authorize(PostPolicy::update, &post).await?;

    let rights = BlogRights::of(&me).await?;
    let post = Post::query().with(Post::tags).find_or_fail(post.id).await?;

    Ok(contracts::render(PostsEditProps {
        post: post_transformer::to_edit(&post),
        options: form_options().await?,
        can_choose_author: rights.publish,
        can_publish: rights.publish,
    }))
}

/// `PUT /admin/blog/posts/{post}`
pub async fn update(
    Authenticated(me): Authenticated<User>,
    mut post: Post,
    form: ValidRequest<UpdatePost>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    update_post::handle(&me, &mut post, input).await?;
    audit::record(
        &request,
        &me,
        "post.updated",
        "post",
        post.id,
        json!({ "title": post.title }),
    )
    .await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.post.saved", &[("title", &post.title)])))
}

/// `DELETE /admin/blog/posts/{post}`
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    post: Post,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(PostPolicy::delete, &post).await?;

    let (id, title) = (post.id, post.title.clone());
    delete_post::handle(post).await?;
    audit::record(&request, &me, "post.deleted", "post", id, json!({ "title": title })).await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.post.deleted", &[("title", &title)])))
}

/// Auteurs, catégories et tags proposés par le formulaire.
async fn form_options() -> laravel::Result<PostFormOptions> {
    let authors = Author::query().order_by(Author::name.asc()).get().await?;
    let categories = Category::query().order_by(Category::name.asc()).get().await?;
    let tags = Tag::query().order_by(Tag::name.asc()).get().await?;

    Ok(PostFormOptions {
        authors: authors.iter().map(taxonomy_transformer::author_option).collect(),
        categories: categories.iter().map(taxonomy_transformer::category).collect(),
        tags: tags.iter().map(taxonomy_transformer::tag).collect(),
    })
}
