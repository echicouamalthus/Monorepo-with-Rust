use crate::modules::blog::models::Post;

/// Les liens `post_tag` partent avec l'article (`cascade`). Les images restent sur le disque :
/// une image peut servir à plusieurs articles.
pub async fn handle(post: Post) -> laravel::Result<()> {
    post.delete().await?;
    Ok(())
}
