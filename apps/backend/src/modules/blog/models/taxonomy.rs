use laravel::model::{BelongsToMany, HasMany, model};

use super::Post;

/// Une rubrique : un article a au plus une catégorie.
#[model(table = "categories")]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub slug: String,

    #[has_many]
    pub posts: HasMany<Post>,
}

/// Un mot-clé : un article en a plusieurs (`post_tag`).
#[model]
pub struct Tag {
    pub id: u64,
    pub name: String,
    pub slug: String,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}
