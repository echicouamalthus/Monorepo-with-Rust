use laravel::auth::{Access, policy};

use crate::modules::auth::User;
use crate::modules::auth::authz::user_can;
use crate::modules::blog::BlogCapability;
use crate::modules::blog::models::Author;
use crate::modules::core::authz::Capability;

/// Catégories et tags.
pub struct TaxonomyPolicy;

#[policy]
impl TaxonomyPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user_can(user, BlogCapability::Taxonomy.name()).await
    }
}

pub struct AuthorPolicy;

#[policy]
impl AuthorPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user_can(user, BlogCapability::Taxonomy.name()).await
    }

    pub async fn update(user: &User, _author: &Author) -> laravel::Result<bool> {
        user_can(user, BlogCapability::Taxonomy.name()).await
    }

    pub async fn delete(user: &User, author: &Author) -> laravel::Result<Access> {
        if !user_can(user, BlogCapability::Taxonomy.name()).await? {
            return Ok(Access::deny("blog.author.cannot_manage"));
        }
        if author.posts().count().await? > 0 {
            return Ok(Access::deny("blog.author.still_signing"));
        }
        Ok(Access::allow())
    }
}
