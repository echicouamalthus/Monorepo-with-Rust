//! Préférences d'affichage. Le thème et la langue vivent dans des cookies (lus par `app.html`
//! pour poser `data-theme` et `lang` dès le premier rendu) ; T3-05 les enregistrera aussi sur le
//! compte (`users.theme`, `users.locale`, FR-012), et la langue par défaut viendra de
//! Paramètres › Général (`general.default_locale`, RG-21).

use laravel::cookie::Cookie;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::modules::core::contracts::LocaleOption;
use crate::modules::core::validators::{UpdateLocale, UpdateTheme};

/// Nom du cookie, lu par les props partagées.
pub const THEME_COOKIE: &str = "theme";

/// Les thèmes connus (D-037) ; le premier est la valeur par défaut.
pub const THEMES: [&str; 2] = ["dark", "light"];

/// Le thème d'une requête : celui du cookie s'il est connu, sinon le sombre.
pub fn theme_of(request: &Request) -> &'static str {
    request
        .cookie(THEME_COOKIE)
        .and_then(|value| THEMES.into_iter().find(|theme| *theme == value))
        .unwrap_or(THEMES[0])
}

/// `PUT /preferences/theme` (menu de l'avatar, M01).
pub async fn update_theme(form: ValidRequest<UpdateTheme>) -> laravel::Result<Redirect> {
    let Some(theme) = THEMES.into_iter().find(|theme| *theme == form.theme) else {
        invalid!(theme => "core.validation.one_of");
    };

    Ok(Redirect::back().with_cookie(Cookie::new(THEME_COOKIE, theme).forever()))
}

/// Nom du cookie de la langue, lu par les props partagées.
pub const LOCALE_COOKIE: &str = "locale";

/// Les langues de l'interface (D-035) et leur libellé dans la bascule ; la première est la
/// valeur par défaut tant que Paramètres › Général n'existe pas.
pub const LOCALES: [(&str, &str); 2] = [("fr", "FR"), ("en", "EN")];

/// La langue d'une requête : celle du cookie si elle est connue, sinon le français.
pub fn locale_of(request: &Request) -> &'static str {
    request
        .cookie(LOCALE_COOKIE)
        .and_then(|value| LOCALES.into_iter().find(|(code, _)| *code == value))
        .map_or(LOCALES[0].0, |(code, _)| code)
}

/// Les choix de la bascule FR / EN, envoyés aux pages (D-105).
pub fn locale_options() -> Vec<LocaleOption> {
    LOCALES
        .iter()
        .map(|(value, label)| LocaleOption {
            value: (*value).to_owned(),
            label: (*label).to_owned(),
        })
        .collect()
}

/// `PUT /preferences/locale` (bascule FR / EN de la barre du haut et de la zone site).
pub async fn update_locale(form: ValidRequest<UpdateLocale>) -> laravel::Result<Redirect> {
    let Some((locale, _)) = LOCALES.into_iter().find(|(code, _)| *code == form.locale) else {
        invalid!(locale => "core.validation.one_of");
    };

    Ok(Redirect::back().with_cookie(Cookie::new(LOCALE_COOKIE, locale).forever()))
}
