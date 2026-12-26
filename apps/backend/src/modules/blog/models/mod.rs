mod author;
mod post;
mod taxonomy;

pub use author::{Author, AuthorFactory};
pub use post::{Post, PostFactory};
pub use taxonomy::{Category, Tag};

use std::future::Future;

use laravel::str::Str;

/// `"Été à Paris"` → `ete-a-paris`, puis `ete-a-paris-2`, `-3`… tant que `taken` répond oui.
pub async fn unique_slug<F, Fut>(text: &str, taken: F) -> laravel::Result<String>
where
    F: Fn(String) -> Fut,
    Fut: Future<Output = laravel::Result<bool>>,
{
    let base = match text.ascii().slug() {
        slug if slug.is_empty() => "sans-titre".to_string(),
        slug => slug,
    };
    let mut candidate = base.clone();
    let mut n = 2;
    while taken(candidate.clone()).await? {
        candidate = format!("{base}-{n}");
        n += 1;
    }
    Ok(candidate)
}
