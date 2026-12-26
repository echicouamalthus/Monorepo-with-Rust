use laravel::auth::{Access, policy};

use crate::modules::auth::authz::user_can;
use crate::modules::auth::{Role, User};
use crate::modules::core::authz::Capability;
use crate::modules::rbac::RbacCapability;
use crate::modules::users::UsersCapability;

pub struct RolePolicy;

#[policy]
impl RolePolicy {
    /// Voir la liste, un rôle et la comparaison : `rbac.view`, ou `rbac.manage` qui l'inclut.
    pub async fn view(user: &User) -> laravel::Result<bool> {
        Ok(user_can(user, RbacCapability::View.name()).await? || user_can(user, RbacCapability::Manage.name()).await?)
    }

    /// Créer ou dupliquer un rôle (M40, M41).
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user_can(user, RbacCapability::Manage.name()).await
    }

    /// Accorder une demande d'accès (M45) attribue un rôle : `rbac.manage` et `rbac.assign`,
    /// le droit de « Ajouter un rôle » sur une fiche (D-121).
    pub async fn grant_access(user: &User) -> laravel::Result<bool> {
        Ok(user_can(user, RbacCapability::Manage.name()).await?
            && user_can(user, UsersCapability::AssignRoles.name()).await?)
    }

    /// L'Administrateur a tous les droits et ne se modifie pas (D-089).
    pub async fn update(user: &User, role: &Role) -> laravel::Result<Access> {
        if !user_can(user, RbacCapability::Manage.name()).await? {
            return Ok(Access::deny("rbac.role.cannot_manage"));
        }
        if role.is_super {
            return Ok(Access::deny("rbac.role.super_locked"));
        }
        Ok(Access::allow())
    }

    /// Ni un rôle système, ni un rôle encore attribué (M43).
    pub async fn delete(user: &User, role: &Role) -> laravel::Result<Access> {
        if !user_can(user, RbacCapability::Manage.name()).await? {
            return Ok(Access::deny("rbac.role.cannot_manage"));
        }
        if role.is_system || role.is_super {
            return Ok(Access::deny("rbac.role.system_locked"));
        }
        if role.users().count().await? > 0 {
            return Ok(Access::deny("rbac.role.still_assigned"));
        }
        Ok(Access::allow())
    }
}
