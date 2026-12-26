use laravel::pagination::Paginator;

use crate::modules::blog::models::Post;

pub const PER_PAGE: u64 = 10;

/// Les articles publiés (zone app), du plus récent au plus ancien.
pub async fn page() -> laravel::Result<Paginator<Post>> {
    Post::query()
        .with((Post::author, Post::category))
        .filter(Post::published_at.is_not_null())
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(PER_PAGE)
        .await
}
