//! Préférences d'affichage. Le thème et la langue vivent dans des cookies (lus par `app.html`
//! pour poser `data-theme` et `lang` dès le premier rendu) ; T3-05 les enregistrera aussi sur le
//! compte (`users.theme`, `users.locale`, FR-012). Sans cookie, la langue et le thème sont ceux
//! de l'organisation (`general.default_locale`, RG-21 ; `appearance.default_theme`, FR-021).

use laravel::cookie::Cookie;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::modules::core::contracts::LocaleOption;
use crate::modules::core::settings;
use crate::modules::core::validators::{UpdateLocale, UpdateTheme};

/// Nom du cookie, lu par les props partagées.
pub const THEME_COOKIE: &str = "theme";

/// Les thèmes connus (D-037).
pub const THEMES: [&str; 2] = ["dark", "light"];

/// Le thème d'une requête : celui du cookie s'il est connu, sinon celui de l'organisation.
pub async fn theme_of(request: &Request) -> laravel::Result<&'static str> {
    let known = |value: &str| THEMES.into_iter().find(|theme| *theme == value);
    if let Some(theme) = request.cookie(THEME_COOKIE).and_then(|value| known(&value)) {
        return Ok(theme);
    }
    Ok(known(&settings::current().await?.default_theme).unwrap_or(THEMES[0]))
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

/// Les langues de l'interface (D-035) et leur libellé dans la bascule.
pub const LOCALES: [(&str, &str); 2] = [("fr", "FR"), ("en", "EN")];

/// La langue d'une requête : celle du cookie si elle est connue, sinon celle de l'organisation.
pub async fn locale_of(request: &Request) -> laravel::Result<&'static str> {
    let known = |value: &str| {
        LOCALES
            .into_iter()
            .find(|(code, _)| *code == value)
            .map(|(code, _)| code)
    };
    if let Some(locale) = request.cookie(LOCALE_COOKIE).and_then(|value| known(&value)) {
        return Ok(locale);
    }
    Ok(known(&settings::current().await?.default_locale).unwrap_or(LOCALES[0].0))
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
