use laravel::model::create;

use super::post_fields::{author_for, clean_content, cover_path};
use crate::modules::auth::User;
use crate::modules::blog::models::{Post, unique_slug};
use crate::modules::blog::validators::StorePost;

/// Un nouvel article est toujours un brouillon.
pub async fn handle(me: &User, input: StorePost) -> laravel::Result<Post> {
    let author_id = author_for(me, input.author_id).await?;
    let content = clean_content(&input.content)?;
    let cover_path = cover_path(input.cover_path)?;
    let slug = unique_slug(&input.title, async |slug| {
        Post::query().filter(Post::slug.eq(slug)).exists().await
    })
    .await?;

    let post = create!(Post {
        author_id,
        category_id: input.category_id,
        title: &input.title,
        slug,
        summary: input.summary,
        content,
        cover_path,
    })
    .await?;
    post.tags().sync(&input.tag_ids).await?;

    Ok(post)
}
