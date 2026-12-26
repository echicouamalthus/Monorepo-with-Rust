use laravel::model::create;

use crate::modules::blog::models::{Category, Tag, unique_slug};

pub async fn category(name: &str) -> laravel::Result<Category> {
    let slug = unique_slug(name, async |slug| {
        Category::query().filter(Category::slug.eq(slug)).exists().await
    })
    .await?;
    create!(Category { name, slug }).await
}

pub async fn tag(name: &str) -> laravel::Result<Tag> {
    let slug = unique_slug(name, async |slug| {
        Tag::query().filter(Tag::slug.eq(slug)).exists().await
    })
    .await?;
    create!(Tag { name, slug }).await
}
