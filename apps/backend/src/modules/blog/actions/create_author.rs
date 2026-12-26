use laravel::model::create;

use crate::modules::blog::models::{Author, unique_slug};
use crate::modules::blog::validators::StoreAuthor;

pub async fn handle(input: StoreAuthor) -> laravel::Result<Author> {
    let slug = unique_slug(&input.name, async |slug| {
        Author::query().filter(Author::slug.eq(slug)).exists().await
    })
    .await?;
    create!(Author {
        user_id: input.user_id,
        name: &input.name,
        slug,
        bio: input.bio,
    })
    .await
}
