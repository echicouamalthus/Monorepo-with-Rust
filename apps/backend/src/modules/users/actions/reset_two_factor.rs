use laravel::db;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::auth::access::revoke_access;
use crate::modules::auth::two_factor;
use crate::modules::core::audit::Origin;

/// M64 et la case « Réinitialiser aussi la double authentification » de M23 (D-121) : le secret
/// et les codes de secours sont effacés, ce qui retire aussi la confiance des appareils (le cookie
/// est lié au secret). Le compte la reconfigure à sa prochaine connexion : S06 si elle est exigée
/// (D-117), sinon depuis Mon profil. `sign_out` ferme en plus ses sessions et ses jetons.
/// Les droits et les garde-fous sont dans `UserPolicy::reset_two_factor`.
pub async fn handle(target: &mut User, sign_out: bool, origin: &Origin) -> laravel::Result<u64> {
    if !two_factor::is_enabled(target).await? {
        invalid!(user => "users.two_factor_reset.not_enabled");
    }
    db::transaction(async |_| {
        two_factor::disable(target).await?;
        let closed = if sign_out { revoke_access(target).await? } else { 0 };
        origin
            .entry("user.two_factor_reset")
            .target("user", target.id)
            .after(json!({ "closed": closed }))
            .record()
            .await?;
        Ok(closed)
    })
    .await
}
