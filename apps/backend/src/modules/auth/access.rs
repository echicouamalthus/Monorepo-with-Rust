//! Qui peut ouvrir une session (RG-03), ce que la connexion enregistre, et la coupure
//! des accès d'un compte suspendu ou désactivé.

use laravel::auth::RememberToken;
use laravel::http::{Next, middleware};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

use super::{ApiToken, SessionRecord, User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::core::settings;

/// La clé du refus pour un compte qui n'est pas actif (ERR-003, ERR-004, ERR-013), sinon `None`.
/// Vérifiée après le mot de passe : un tiers n'apprend rien du statut d'un compte.
pub fn login_refusal(user: &User) -> Option<&'static str> {
    match user.status {
        UserStatus::Active => None,
        UserStatus::Invited => Some("auth.login.not_activated"),
        UserStatus::Suspended => Some("auth.login.suspended"),
        UserStatus::Deactivated => Some("auth.login.deactivated"),
    }
}

/// « Dernière connexion » (S20, S21) et entrée `auth.login` de l'historique (S23).
/// `client` : `web` ou le nom de l'appareil mobile.
pub async fn record_login(user: &mut User, origin: &Origin, client: &str) -> laravel::Result<()> {
    update!(user {
        last_login_at: laravel::now()
    })
    .await?;
    origin
        .entry("auth.login")
        .target("user", user.id)
        .after(json!({ "client": client }))
        .record()
        .await
}

/// Entrée `auth.login_failed`, rattachée au compte quand l'adresse en désigne un.
/// `reason` : `password` ou le statut qui a fait refuser la connexion.
pub async fn record_failed_login(email: &str, reason: &str, origin: &Origin) -> laravel::Result<()> {
    let mut entry = origin.entry("auth.login_failed").after(json!({ "reason": reason }));
    if let Some(user) = User::first_where(User::email.eq(email)).await? {
        entry = entry.target("user", user.id);
    }
    entry.record().await
}

/// Ferme toutes les sessions web du compte, révoque ses jetons d'API et invalide son
/// « rester connecté » (suspension, désactivation, M26). Renvoie le nombre de sessions et
/// de jetons fermés.
pub async fn revoke_access(user: &mut User) -> laravel::Result<u64> {
    let sessions = SessionRecord::query()
        .filter(SessionRecord::user_id.eq(user.id))
        .delete()
        .await?;
    let tokens = ApiToken::query().filter(ApiToken::user_id.eq(user.id)).delete().await?;
    update!(user {
        remember_token: None::<RememberToken>
    })
    .await?;
    Ok(sessions + tokens)
}

/// Un mot de passe temporaire lisible, à dicter ou recopier : « Tavu-9281-Kemo » (D-114).
/// Il n'est jamais enregistré en clair, ni envoyé par e-mail, ni journalisé.
pub fn temporary_password() -> String {
    const CONSONANTS: &[u8] = b"bdfgkmnprstvz";
    const VOWELS: &[u8] = b"aeiou";
    let seed = laravel::str::random(16);
    let bytes = seed.as_bytes();
    let word = |from: usize| -> String {
        (0..4)
            .map(|i| {
                let set = if i % 2 == 0 { CONSONANTS } else { VOWELS };
                let letter = set[usize::from(bytes[from + i]) % set.len()];
                char::from(if i == 0 { letter.to_ascii_uppercase() } else { letter })
            })
            .collect()
    };
    let digits: String = bytes[4..8].iter().map(|byte| char::from(b'0' + byte % 10)).collect();
    format!("{}-{digits}-{}", word(0), word(8))
}

/// Les pages qu'un compte au mot de passe temporaire peut encore ouvrir : S07, la
/// déconnexion et ses préférences d'affichage.
const ALLOWED_WHILE_TEMPORARY: [&str; 3] = ["/password/change", "/logout", "/preferences/"];

/// Tant que `must_change_password` est vrai, toute page renvoie vers S07 (D-114).
#[middleware]
pub async fn require_password_change(request: Request, next: Next) -> laravel::Result<Response> {
    let path = request.uri().path().to_owned();
    if !ALLOWED_WHILE_TEMPORARY.iter().any(|allowed| path.starts_with(allowed))
        && let Some(user) = request.user::<User>().await?
        && user.must_change_password
    {
        return Ok(Redirect::to("/password/change").into_response());
    }
    Ok(next.run(request).await)
}

/// `PruneExpiredSessions` (02 §5.3, D-058) : supprime les sessions inactives depuis plus que
/// `auth.session_idle_minutes`. Renvoie le nombre de sessions supprimées.
pub async fn prune_idle_sessions() -> laravel::Result<u64> {
    let idle = settings::current().await?.session_idle_minutes;
    let cutoff = laravel::now().minus(idle.minutes()).timestamp();
    SessionRecord::query()
        .filter(SessionRecord::last_activity.lt(cutoff))
        .delete()
        .await
}
