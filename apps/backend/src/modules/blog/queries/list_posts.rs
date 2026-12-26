use laravel::pagination::Paginator;

use crate::modules::blog::models::Post;

pub const PER_PAGE: u64 = 15;

/// Tous les articles (admin), les plus récents d'abord ; filtre sur le titre et le statut.
pub async fn handle(search: Option<&str>, status: Option<&str>) -> laravel::Result<Paginator<Post>> {
    let mut query = Post::query()
        .with((Post::author, Post::category))
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc());
    if let Some(search) = search.map(str::trim).filter(|search| !search.is_empty()) {
        query = query.filter(Post::title.contains(search));
    }
    query = match status {
        Some("draft") => query.filter(Post::published_at.is_null()),
        Some("published") => query.filter(Post::published_at.is_not_null()),
        _ => query,
    };

    Ok(query.paginate(PER_PAGE).await?.with_query_string())
}
