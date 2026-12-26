use laravel::auth::policy;

use crate::modules::auth::User;
use crate::modules::auth::authz::user_can;
use crate::modules::core::authz::Capability;
use crate::modules::teams::TeamsCapability;

/// Un droit par action (05 §4). La portée (ses équipes seulement) arrive avec T4c.
pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    /// S30 et S31.
    pub async fn view(user: &User) -> laravel::Result<bool> {
        user_can(user, TeamsCapability::View.name()).await
    }

    /// M30.
    pub async fn create(user: &User) -> laravel::Result<bool> {
        user_can(user, TeamsCapability::Create.name()).await
    }

    /// M31.
    pub async fn update(user: &User) -> laravel::Result<bool> {
        user_can(user, TeamsCapability::Update.name()).await
    }

    /// M32 et M33.
    pub async fn manage_members(user: &User) -> laravel::Result<bool> {
        user_can(user, TeamsCapability::ManageMembers.name()).await
    }

    /// M34.
    pub async fn delete(user: &User) -> laravel::Result<bool> {
        user_can(user, TeamsCapability::Delete.name()).await
    }
}
