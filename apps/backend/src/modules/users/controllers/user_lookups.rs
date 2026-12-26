use laravel::prelude::*;

use crate::modules::auth::{User, UserStatus};
use crate::modules::core::controllers::preferences;
use crate::modules::core::i18n::translate;
use crate::modules::users::contracts::PersonHit;
use crate::modules::users::mockup;
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::validators::PeopleLookup;

/// Comptes montrés dans la palette : de quoi choisir sans faire défiler.
const SHOWN: u64 = 5;

/// `GET /admin/users/lookup?q=…` — le groupe « Utilisateurs » de la recherche Ctrl K : nom,
/// e-mail ou statut dans la langue de l'interface (« susp » trouve les comptes suspendus), à
/// partir de deux caractères.
pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(lookup): Query<PeopleLookup>,
    request: Request,
) -> laravel::Result<Json<Vec<PersonHit>>> {
    me.authorize(UserPolicy::view_any, ()).await?;

    let term = lookup.q.as_deref().map(str::trim).unwrap_or_default();
    if term.chars().count() < 2 {
        return Ok(Json(Vec::new()));
    }
    let locale = preferences::locale_of(&request);
    let wanted = fold(term);
    let statuses: Vec<UserStatus> = UserStatus::ALL
        .into_iter()
        .filter(|status| fold(&translate(locale, &format!("users.status.{}", status.code()), &[])).starts_with(&wanted))
        .collect();
    let hits = User::query()
        .filter(User::name.contains(term) | User::email.contains(term) | User::status.is_in(&statuses))
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .limit(SHOWN)
        .get()
        .await?
        .into_iter()
        .map(|user| PersonHit {
            id: user.id,
            status_label: format!("users.status.{}", user.status.code()),
            team: mockup::team_of(&user.email).map(str::to_owned),
            href: format!("/admin/users/{}", user.id),
            name: user.name,
        })
        .collect();
    Ok(Json(hits))
}

/// Minuscules sans accents, pour comparer une saisie à un libellé.
fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}
