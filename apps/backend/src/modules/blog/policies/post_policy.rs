use laravel::auth::{Access, policy};

use crate::modules::auth::User;
use crate::modules::auth::authz::grants_for;
use crate::modules::blog::BlogCapability;
use crate::modules::blog::models::{Author, Post};
use crate::modules::core::authz::Capability;

/// Les droits blog d'un utilisateur, lus une fois (et réutilisés pour chaque ligne d'une liste).
#[derive(Debug, Clone, Copy)]
pub struct BlogRights {
    pub write: bool,
    pub publish: bool,
    pub delete: bool,
    /// Le profil d'auteur relié au compte.
    pub author_id: Option<u64>,
}

impl BlogRights {
    pub async fn of(user: &User) -> laravel::Result<Self> {
        let grants = grants_for(user).await?;
        Ok(Self {
            write: grants.allows(BlogCapability::Write.name()),
            publish: grants.allows(BlogCapability::Publish.name()),
            delete: grants.allows(BlogCapability::Delete.name()),
            author_id: Author::of(user).await?.map(|author| author.id),
        })
    }

    /// Choix A : un rédacteur modifie ses brouillons ; un article publié, seul un éditeur.
    pub fn update(&self, post: &Post) -> Access {
        if self.publish {
            return Access::allow();
        }
        if !self.write {
            return Access::deny("blog.post.cannot_edit");
        }
        if post.is_published() {
            return Access::deny("blog.post.published_edit_forbidden");
        }
        if self.author_id != Some(post.author_id) {
            return Access::deny("blog.post.own_only");
        }
        Access::allow()
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        let rights = BlogRights::of(user).await?;
        Ok(rights.write || rights.publish)
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(BlogRights::of(user).await?.write)
    }

    pub async fn update(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(BlogRights::of(user).await?.update(post))
    }

    pub async fn publish(user: &User, _post: &Post) -> laravel::Result<bool> {
        Ok(BlogRights::of(user).await?.publish)
    }

    pub async fn delete(user: &User, _post: &Post) -> laravel::Result<bool> {
        Ok(BlogRights::of(user).await?.delete)
    }
}
