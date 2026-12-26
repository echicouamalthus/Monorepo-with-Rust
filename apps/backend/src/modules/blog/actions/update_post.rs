use laravel::model::update;

use super::post_fields::{author_for, clean_content, cover_path};
use crate::modules::auth::User;
use crate::modules::blog::models::Post;
use crate::modules::blog::validators::UpdatePost;

/// Le slug ne change pas : l'URL d'un article reste stable.
pub async fn handle(me: &User, post: &mut Post, input: UpdatePost) -> laravel::Result<()> {
    let author_id = author_for(me, input.author_id.or(Some(post.author_id))).await?;
    let content = clean_content(&input.content)?;
    let cover_path = cover_path(input.cover_path)?;

    update!(post {
        author_id,
        category_id: input.category_id,
        title: &input.title,
        summary: input.summary,
        content,
        cover_path,
    })
    .await?;
    post.tags().sync(&input.tag_ids).await?;

    Ok(())
}
