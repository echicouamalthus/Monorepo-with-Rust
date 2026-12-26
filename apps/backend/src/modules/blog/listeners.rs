use laravel::event::{Event, listener};

use super::events::PostPublished;

/// Pour l'instant une ligne de journal ; la décision 4 (queue) dira où brancher l'audit
/// et les notifications.
#[listener]
pub async fn log_post_published(event: Event<PostPublished>) {
    tracing::info!(
        post_id = event.post_id,
        author_id = event.author_id,
        published_by = event.published_by,
        "Article publié : {}",
        event.title
    );
}
