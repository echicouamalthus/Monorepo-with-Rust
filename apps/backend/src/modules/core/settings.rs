//! Les paramètres de l'organisation vus par les autres modules (05 §3.6, D-078). `core` n'en
//! connaît que la forme ; `settings` les lit en base, applique valeurs par défaut et bornes, et
//! enregistre l'implémentation de [`SettingsReader`].

use std::sync::Arc;

use async_trait::async_trait;
use laravel::container::Inject;

/// Les valeurs déjà lues et bornées : une clé absente ou hors bornes vaut sa valeur par défaut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrgSettings {
    /// `general.timezone` : le fuseau d'un compte qui n'a pas choisi le sien.
    pub timezone: String,
    /// `general.default_locale` : la langue d'un visiteur sans cookie (RG-21).
    pub default_locale: String,
    /// `general.phone_country` : le pays ISO 3166 des numéros saisis sans indicatif (RG-26).
    pub phone_country: String,
    /// L'indicatif de ce pays, ex. `+225`.
    pub phone_prefix: String,
    /// `appearance.default_theme` : le thème d'un visiteur sans cookie (FR-021).
    pub default_theme: String,
    /// `auth.password_min_length` (D-055), jamais moins de [`PASSWORD_FLOOR`].
    pub password_min_length: u32,
    /// `auth.two_factor_required` : la 2FA pour tous les comptes (RG-17).
    pub two_factor_required: bool,
    /// `auth.invitation_ttl_days` (D-050), de 1 à 30.
    pub invitation_ttl_days: i64,
    /// `auth.session_idle_minutes` (D-058), de 15 à 1440.
    pub session_idle_minutes: i64,
}

/// La longueur sous laquelle aucun réglage ne descend : la règle des formulaires.
pub const PASSWORD_FLOOR: u32 = 8;

#[async_trait]
pub trait SettingsReader: Send + Sync {
    async fn read(&self) -> laravel::Result<OrgSettings>;
}

/// Les paramètres de la requête en cours, lus une seule fois.
#[laravel::once]
pub async fn current() -> laravel::Result<Arc<OrgSettings>> {
    let reader: Inject<dyn SettingsReader> = laravel::resolve::<dyn SettingsReader>().await?;
    Ok(Arc::new(reader.read().await?))
}
