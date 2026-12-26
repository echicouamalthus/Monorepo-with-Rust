//! Le blog côté lecteurs (zone app) : seuls les articles publiés.

use laravel::inertia::Page;

use crate::modules::blog::contracts::{ArticlesIndexProps, ArticlesShowProps};
use crate::modules::blog::models::Post;
use crate::modules::blog::queries::published_posts;
use crate::modules::blog::transformers::post_transformer;
use crate::modules::core::contracts;

/// `GET /blog`
pub async fn index() -> laravel::Result<Page> {
    let posts = published_posts::page().await?;

    Ok(contracts::render(ArticlesIndexProps {
        posts: post_transformer::to_cards(&posts),
    }))
}

/// `GET /blog/{post:slug}` : un brouillon répond 404.
pub async fn show(post: Post) -> laravel::Result<Page> {
    laravel::abort_unless(post.is_published(), 404)?;

    let post = Post::query()
        .with((Post::author, Post::category, Post::tags))
        .find_or_fail(post.id)
        .await?;

    Ok(contracts::render(ArticlesShowProps {
        post: post_transformer::to_show(&post),
    }))
}
