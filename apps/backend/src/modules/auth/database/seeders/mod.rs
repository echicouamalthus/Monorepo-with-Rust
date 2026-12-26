use laravel::db::seeder;
use laravel::model::create;

use crate::modules::auth::{Role, RoleCapability, User};

/// Rôles de base et comptes de démo (mot de passe : `password`). Peut être relancé :
/// un compte qui existe déjà n'est pas recréé.
#[seeder]
pub async fn auth_demo() -> laravel::Result<()> {
    let super_admin = Role::named(Role::SUPER_ADMIN, "Super administrateur", true).await?;
    let member = Role::named(Role::MEMBER, "Membre", false).await?;
    let manager = Role::named("manager", "Gestionnaire", false).await?;
    RoleCapability::grant(&manager, &["admin.access", "users.view"]).await?;

    for (first_name, last_name, email, role) in [
        ("Admin", "Nitro", "admin@example.com", &super_admin),
        ("Membre", "Démo", "member@example.com", &member),
        ("Gestionnaire", "Démo", "manager@example.com", &manager),
    ] {
        if User::first_where(User::email.eq(email)).await?.is_some() {
            continue;
        }
        let name = User::full_name(first_name, last_name);
        let user = create!(User::factory() { name, first_name, last_name, email }).await?;
        user.roles().attach(role).await?;
    }

    Ok(())
}
