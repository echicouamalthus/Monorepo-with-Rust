use laravel::db;
use laravel::model::update;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::access::{revoke_access, temporary_password};
use crate::modules::auth::contracts::IssuedPassword;
use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::users::guards;

/// M23 vaut pour un compte actif, et pas pour le sien (RG-09) : on change son propre mot de passe
/// soi-même.
pub fn check(actor: &User, target: &User) -> laravel::Result<()> {
    guards::not_self(actor, target, "users.password_reset.cannot_self")?;
    if target.status != UserStatus::Active {
        invalid!(user => "users.password_reset.not_active");
    }
    Ok(())
}

/// M23 « Générer un mot de passe temporaire » (D-114) : l'ancien cesse de fonctionner tout de
/// suite, ce qui ferme aussi ses sessions web ; `sign_out` révoque en plus ses jetons mobiles.
/// Le mot de passe en clair ne sort d'ici que vers E24.
pub async fn temporary(
    actor: &User,
    target: &mut User,
    sign_out: bool,
    origin: &Origin,
) -> laravel::Result<(IssuedPassword, u64)> {
    check(actor, target)?;
    let password = temporary_password();

    let closed = db::transaction(async |_| {
        update!(target {
            password: &password,
            must_change_password: true,
        })
        .await?;
        let closed = if sign_out { revoke_access(target).await? } else { 0 };
        origin
            .entry("user.password_reset")
            .target("user", target.id)
            .after(json!({ "method": "temporary", "closed": closed }))
            .record()
            .await?;
        Ok(closed)
    })
    .await?;

    Ok((
        IssuedPassword {
            name: target.name.clone(),
            email: target.email.clone(),
            password,
        },
        closed,
    ))
}
