//! La publication d'un article, en sous-ressource : `POST` publie, `DELETE` dépublie.

use laravel::prelude::*;
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::blog::actions::{publish_post, unpublish_post};
use crate::modules::blog::audit;
use crate::modules::blog::models::Post;
use crate::modules::blog::policies::PostPolicy;
use crate::modules::core::i18n::message;

/// `POST /admin/blog/posts/{post}/publication`
pub async fn store(
    Authenticated(me): Authenticated<User>,
    mut post: Post,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(PostPolicy::publish, &post).await?;

    publish_post::handle(&me, &mut post).await?;
    audit::record(
        &request,
        &me,
        "post.published",
        "post",
        post.id,
        json!({ "title": post.title }),
    )
    .await?;

    Ok(Redirect::back().with("status", message("blog.post.published", &[("title", &post.title)])))
}

/// `DELETE /admin/blog/posts/{post}/publication`
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    mut post: Post,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(PostPolicy::publish, &post).await?;

    unpublish_post::handle(&mut post).await?;
    audit::record(
        &request,
        &me,
        "post.updated",
        "post",
        post.id,
        json!({ "title": post.title, "status": "draft" }),
    )
    .await?;

    Ok(Redirect::back().with("status", message("blog.post.unpublished", &[("title", &post.title)])))
}
