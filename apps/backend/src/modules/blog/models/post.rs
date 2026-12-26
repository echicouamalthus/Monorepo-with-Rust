use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::{Author, Category, Tag};

#[model]
pub struct Post {
    pub id: u64,
    pub author_id: u64,
    pub category_id: Option<u64>,
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    /// HTML nettoyé (`blog::content::sanitize`).
    pub content: String,
    /// Chemin sur le disque `public`, servi à `/storage/<cover_path>`.
    pub cover_path: Option<String>,
    /// `None` : brouillon.
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub author: BelongsTo<Author>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
}

impl Post {
    pub fn is_published(&self) -> bool {
        self.published_at.is_some()
    }

    pub fn cover_url(&self) -> Option<String> {
        self.cover_path.as_ref().map(|path| format!("/storage/{path}"))
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            author: Author::factory(),
            title: fake.sentence(),
            slug: fake.unique().slug(),
            content: format!("<p>{}</p>", fake.paragraph()),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.published_at(laravel::now()))
    }
}
