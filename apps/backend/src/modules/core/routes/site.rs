use laravel::prelude::*;

use crate::modules::core::controllers::{home, preferences};

/// Zone site : la vitrine `/` (S00) et le choix de la langue, ouvert aux invités (écran de
/// connexion compris).
pub fn routes(route: &mut Router) {
    route.get("/", home::site);
    route.put("/preferences/locale", preferences::update_locale);
}
