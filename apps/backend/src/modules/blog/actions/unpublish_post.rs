use laravel::model::update;
use laravel::time::Timestamp;

use crate::modules::blog::models::Post;

/// Repasse l'article en brouillon.
pub async fn handle(post: &mut Post) -> laravel::Result<()> {
    update!(post {
        published_at: None::<Timestamp>
    })
    .await?;
    Ok(())
}
