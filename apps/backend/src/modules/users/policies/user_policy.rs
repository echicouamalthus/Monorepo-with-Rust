use laravel::auth::{Access, policy};

use crate::modules::auth::User;
use crate::modules::auth::authz::{grants_for, user_access, user_can};
use crate::modules::core::authz::Capability;
use crate::modules::users::UsersCapability;

/// Sur un compte précis, la portée du droit compte : hors portée, 404 (D-123).
pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user_can(user, UsersCapability::View.name()).await
    }

    pub async fn view(user: &User, target: &User) -> laravel::Result<Access> {
        user_access(user, UsersCapability::View.name(), target.id).await
    }

    /// Inviter (S25), renvoyer ou révoquer une invitation (S27).
    pub async fn invite(user: &User) -> laravel::Result<bool> {
        user_can(user, UsersCapability::Invite.name()).await
    }

    /// Importer un fichier CSV (S26).
    pub async fn import(user: &User) -> laravel::Result<bool> {
        user_can(user, UsersCapability::Import.name()).await
    }

    /// M23 : lien par e-mail ou mot de passe temporaire.
    pub async fn reset_password(user: &User, target: &User) -> laravel::Result<Access> {
        user_access(user, UsersCapability::ResetPassword.name(), target.id).await
    }

    /// M64 et la case de M23 (D-121) : ni soi-même (Mon profil), ni un super-admin, sauf par un
    /// super-admin.
    pub async fn reset_two_factor(user: &User, target: &User) -> laravel::Result<Access> {
        if !user_can(user, UsersCapability::ResetTwoFactor.name()).await? {
            return Ok(Access::deny("users.two_factor_reset.forbidden"));
        }
        if target.id == user.id {
            return Ok(Access::deny("users.two_factor_reset.cannot_self"));
        }
        if grants_for(target).await?.is_super && !grants_for(user).await?.is_super {
            return Ok(Access::deny("users.two_factor_reset.cannot_super_admin"));
        }
        Ok(Access::allow())
    }

    /// Modifier le profil, fermer les sessions (05 §4).
    pub async fn update(user: &User, target: &User) -> laravel::Result<Access> {
        user_access(user, UsersCapability::Update.name(), target.id).await
    }

    /// Suspendre, désactiver, réactiver. Les garde-fous RG-08 et RG-09 sont dans les actions.
    pub async fn suspend(user: &User, target: &User) -> laravel::Result<Access> {
        user_access(user, UsersCapability::Suspend.name(), target.id).await
    }

    /// Attribuer et retirer un rôle direct (M24, M25) : `rbac.assign` (D-076).
    pub async fn assign_roles(user: &User, target: &User) -> laravel::Result<Access> {
        user_access(user, UsersCapability::AssignRoles.name(), target.id).await
    }

    /// M29 « Attribuer un rôle » : le droit, sans compte précis.
    pub async fn assign_roles_any(user: &User) -> laravel::Result<bool> {
        user_can(user, UsersCapability::AssignRoles.name()).await
    }

    /// M29 « Suspendre », « Désactiver » : le droit, sans compte précis.
    pub async fn suspend_any(user: &User) -> laravel::Result<bool> {
        user_can(user, UsersCapability::Suspend.name()).await
    }

    /// Comme l'`ImpersonatePolicy` du starter Adonis : ni soi-même, ni un super-admin.
    /// « Pas pendant une impersonation » est vérifié par le contrôleur (c'est la session qui le sait).
    pub async fn impersonate(user: &User, target: &User) -> laravel::Result<Access> {
        if !user_can(user, UsersCapability::Impersonate.name()).await? {
            return Ok(Access::deny("users.impersonation.forbidden"));
        }
        if target.id == user.id {
            return Ok(Access::deny("users.impersonation.cannot_self"));
        }
        if grants_for(target).await?.is_super {
            return Ok(Access::deny("users.impersonation.cannot_super_admin"));
        }
        Ok(Access::allow())
    }
}
