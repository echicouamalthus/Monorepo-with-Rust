//! Les clés des paramètres (05 §3.6) : type, bornes et valeur par défaut. Une clé absente de la
//! table, ou dont la valeur ne respecte plus ses bornes, vaut sa valeur par défaut.

use serde_json::{Value, json};

use crate::modules::core::settings::PASSWORD_FLOOR;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingKey {
    GeneralName,
    GeneralLogoPath,
    GeneralTimezone,
    GeneralDateFormat,
    GeneralDefaultLocale,
    GeneralPhoneCountry,
    AppearanceDefaultTheme,
    AuthPasswordMinLength,
    AuthTwoFactorRequired,
    AuthSsoGoogleEnabled,
    AuthSsoMicrosoftEnabled,
    AuthInvitationTtlDays,
    AuthSessionIdleMinutes,
    /// `modules.<code>.enabled` (RG-20).
    ModuleEnabled(String),
    NavigationOrder,
    HomeLayoutAdmin,
    HomeLayoutApp,
}

/// Les indicatifs des pays proposés pour `general.phone_country` (RG-26).
const DIALING_CODES: [(&str, &str); 16] = [
    ("CI", "+225"),
    ("SN", "+221"),
    ("ML", "+223"),
    ("BF", "+226"),
    ("NE", "+227"),
    ("TG", "+228"),
    ("BJ", "+229"),
    ("GN", "+224"),
    ("GH", "+233"),
    ("NG", "+234"),
    ("CM", "+237"),
    ("GA", "+241"),
    ("CD", "+243"),
    ("MA", "+212"),
    ("FR", "+33"),
    ("BE", "+32"),
];

/// L'indicatif d'un pays ISO 3166, s'il est proposé.
pub fn dialing_code(country: &str) -> Option<&'static str> {
    DIALING_CODES
        .iter()
        .find(|(code, _)| *code == country)
        .map(|(_, prefix)| *prefix)
}

fn integer_in(value: &Value, min: i64, max: i64) -> bool {
    value.as_i64().is_some_and(|number| (min..=max).contains(&number))
}

fn one_of(value: &Value, choices: &[&str]) -> bool {
    value.as_str().is_some_and(|text| choices.contains(&text))
}

fn text(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| !text.trim().is_empty() && text.len() <= 255)
}

impl SettingKey {
    pub fn code(&self) -> String {
        match self {
            Self::GeneralName => "general.name".to_owned(),
            Self::GeneralLogoPath => "general.logo_path".to_owned(),
            Self::GeneralTimezone => "general.timezone".to_owned(),
            Self::GeneralDateFormat => "general.date_format".to_owned(),
            Self::GeneralDefaultLocale => "general.default_locale".to_owned(),
            Self::GeneralPhoneCountry => "general.phone_country".to_owned(),
            Self::AppearanceDefaultTheme => "appearance.default_theme".to_owned(),
            Self::AuthPasswordMinLength => "auth.password_min_length".to_owned(),
            Self::AuthTwoFactorRequired => "auth.two_factor_required".to_owned(),
            Self::AuthSsoGoogleEnabled => "auth.sso_google_enabled".to_owned(),
            Self::AuthSsoMicrosoftEnabled => "auth.sso_microsoft_enabled".to_owned(),
            Self::AuthInvitationTtlDays => "auth.invitation_ttl_days".to_owned(),
            Self::AuthSessionIdleMinutes => "auth.session_idle_minutes".to_owned(),
            Self::ModuleEnabled(module) => format!("modules.{module}.enabled"),
            Self::NavigationOrder => "navigation.order".to_owned(),
            Self::HomeLayoutAdmin => "home.layout.admin".to_owned(),
            Self::HomeLayoutApp => "home.layout.app".to_owned(),
        }
    }

    /// La clé d'un code stocké, `None` pour une clé inconnue.
    pub fn parse(code: &str) -> Option<Self> {
        Some(match code {
            "general.name" => Self::GeneralName,
            "general.logo_path" => Self::GeneralLogoPath,
            "general.timezone" => Self::GeneralTimezone,
            "general.date_format" => Self::GeneralDateFormat,
            "general.default_locale" => Self::GeneralDefaultLocale,
            "general.phone_country" => Self::GeneralPhoneCountry,
            "appearance.default_theme" => Self::AppearanceDefaultTheme,
            "auth.password_min_length" => Self::AuthPasswordMinLength,
            "auth.two_factor_required" => Self::AuthTwoFactorRequired,
            "auth.sso_google_enabled" => Self::AuthSsoGoogleEnabled,
            "auth.sso_microsoft_enabled" => Self::AuthSsoMicrosoftEnabled,
            "auth.invitation_ttl_days" => Self::AuthInvitationTtlDays,
            "auth.session_idle_minutes" => Self::AuthSessionIdleMinutes,
            "navigation.order" => Self::NavigationOrder,
            "home.layout.admin" => Self::HomeLayoutAdmin,
            "home.layout.app" => Self::HomeLayoutApp,
            other => {
                let module = other.strip_prefix("modules.")?.strip_suffix(".enabled")?;
                if module.is_empty() || module.contains('.') {
                    return None;
                }
                Self::ModuleEnabled(module.to_owned())
            }
        })
    }

    pub fn default_value(&self) -> Value {
        match self {
            Self::GeneralName => json!("Nitro"),
            Self::GeneralTimezone => json!("Africa/Abidjan"),
            Self::GeneralDateFormat => json!("dd/MM/yyyy"),
            Self::GeneralDefaultLocale => json!("fr"),
            Self::GeneralPhoneCountry => json!("CI"),
            Self::AppearanceDefaultTheme => json!("dark"),
            Self::AuthPasswordMinLength => json!(12),
            Self::AuthTwoFactorRequired | Self::AuthSsoGoogleEnabled | Self::AuthSsoMicrosoftEnabled => json!(false),
            Self::AuthInvitationTtlDays => json!(7),
            Self::AuthSessionIdleMinutes => json!(120),
            Self::ModuleEnabled(_) => json!(true),
            Self::GeneralLogoPath | Self::NavigationOrder | Self::HomeLayoutAdmin | Self::HomeLayoutApp => Value::Null,
        }
    }

    /// La valeur respecte-t-elle le type et les bornes de la clé ? (ERR-062 à l'enregistrement.)
    pub fn accepts(&self, value: &Value) -> bool {
        match self {
            Self::GeneralName | Self::GeneralTimezone | Self::GeneralDateFormat => text(value),
            Self::GeneralLogoPath => value.is_null() || text(value),
            Self::GeneralDefaultLocale => one_of(value, &["fr", "en"]),
            Self::GeneralPhoneCountry => value.as_str().and_then(dialing_code).is_some(),
            Self::AppearanceDefaultTheme => one_of(value, &["dark", "light"]),
            Self::AuthPasswordMinLength => integer_in(value, i64::from(PASSWORD_FLOOR), 128),
            Self::AuthTwoFactorRequired
            | Self::AuthSsoGoogleEnabled
            | Self::AuthSsoMicrosoftEnabled
            | Self::ModuleEnabled(_) => value.is_boolean(),
            Self::AuthInvitationTtlDays => integer_in(value, 1, 30),
            Self::AuthSessionIdleMinutes => integer_in(value, 15, 1440),
            Self::NavigationOrder => {
                value.is_null() || value.as_array().is_some_and(|keys| keys.iter().all(Value::is_string))
            }
            Self::HomeLayoutAdmin | Self::HomeLayoutApp => value.is_null() || value.is_array(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_respects_its_bounds() {
        for code in [
            "general.name",
            "general.logo_path",
            "general.timezone",
            "general.date_format",
            "general.default_locale",
            "general.phone_country",
            "appearance.default_theme",
            "auth.password_min_length",
            "auth.two_factor_required",
            "auth.sso_google_enabled",
            "auth.sso_microsoft_enabled",
            "auth.invitation_ttl_days",
            "auth.session_idle_minutes",
            "modules.users.enabled",
            "navigation.order",
            "home.layout.admin",
            "home.layout.app",
        ] {
            let key = SettingKey::parse(code).expect(code);
            assert_eq!(key.code(), code);
            assert!(key.accepts(&key.default_value()), "{code}");
        }
    }

    #[test]
    fn bounds_refuse_values_out_of_range() {
        assert!(!SettingKey::AuthPasswordMinLength.accepts(&json!(7)));
        assert!(!SettingKey::AuthInvitationTtlDays.accepts(&json!(31)));
        assert!(!SettingKey::AuthSessionIdleMinutes.accepts(&json!(10)));
        assert!(!SettingKey::GeneralDefaultLocale.accepts(&json!("de")));
        assert!(!SettingKey::GeneralPhoneCountry.accepts(&json!("XX")));
        assert_eq!(SettingKey::parse("modules..enabled"), None);
        assert_eq!(SettingKey::parse("inconnu"), None);
    }
}
