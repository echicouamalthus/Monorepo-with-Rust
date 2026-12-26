use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::Post;
use crate::modules::auth::User;

/// Celui qui signe un article. Entité à part du compte : un auteur invité n'a pas de `user_id`,
/// et un compte a au plus un profil d'auteur.
#[model]
pub struct Author {
    pub id: u64,
    pub user_id: Option<u64>,
    pub name: String,
    pub slug: String,
    pub bio: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[has_many]
    pub posts: HasMany<Post>,
}

impl Author {
    /// Le profil d'auteur relié au compte `user`, s'il existe.
    pub async fn of(user: &User) -> laravel::Result<Option<Self>> {
        Author::first_where(Author::user_id.eq(user.id)).await
    }

    pub fn belongs_to(&self, user: &User) -> bool {
        self.user_id == Some(user.id)
    }
}

#[factory(Author)]
pub struct AuthorFactory;

impl AuthorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Author> {
        create!(Author {
            name: fake.name(),
            slug: fake.unique().slug(),
        })
    }
}
