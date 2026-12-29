use laravel::auth::{Access, policy};

use crate::modules::auth::User;
use crate::modules::auth::authz::{team_access, user_can};
use crate::modules::core::authz::Capability;
use crate::modules::teams::TeamsCapability;
use crate::modules::teams::models::Team;

/// Un droit par action (05 §4). Sur une équipe précise, la portée compte : « Soi » et « Équipe »
/// n'atteignent que ses équipes, les autres répondent 404 (D-123).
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

    /// S31 d'une équipe précise.
    pub async fn view_team(user: &User, team: &Team) -> laravel::Result<Access> {
        team_access(user, TeamsCapability::View.name(), team.id).await
    }

    /// M31 d'une équipe précise.
    pub async fn update_team(user: &User, team: &Team) -> laravel::Result<Access> {
        team_access(user, TeamsCapability::Update.name(), team.id).await
    }

    /// M32 et M33 d'une équipe précise.
    pub async fn manage_team_members(user: &User, team: &Team) -> laravel::Result<Access> {
        team_access(user, TeamsCapability::ManageMembers.name(), team.id).await
    }

    /// M34.
    pub async fn delete(user: &User) -> laravel::Result<bool> {
        user_can(user, TeamsCapability::Delete.name()).await
    }
}
