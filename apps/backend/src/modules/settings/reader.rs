//! L'implémentation de `core::settings::SettingsReader` : la table `settings` par-dessus les
//! valeurs par défaut des clés.

use std::collections::HashMap;

use async_trait::async_trait;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

use super::enums::{SettingKey, dialing_code};
use crate::modules::core::settings::{OrgSettings, SettingsReader};

/// Une clé modifiée (05 §3.6).
#[model]
pub struct Setting {
    #[key]
    pub key: String,
    pub value: Value,
    pub updated_by: Option<u64>,
    #[default]
    pub updated_at: Timestamp,
}

pub struct Reader;

/// Les valeurs stockées, chacune vérifiée contre sa clé.
struct Stored(HashMap<String, Value>);

impl Stored {
    fn get(&self, key: SettingKey) -> Value {
        self.0
            .get(&key.code())
            .filter(|value| key.accepts(value))
            .cloned()
            .unwrap_or_else(|| key.default_value())
    }

    fn text(&self, key: SettingKey) -> String {
        self.get(key).as_str().unwrap_or_default().to_owned()
    }

    fn integer(&self, key: SettingKey) -> i64 {
        self.get(key).as_i64().unwrap_or_default()
    }
}

#[async_trait]
impl SettingsReader for Reader {
    async fn read(&self) -> laravel::Result<OrgSettings> {
        let stored = Stored(
            Setting::query()
                .get()
                .await?
                .into_iter()
                .map(|setting| (setting.key, setting.value))
                .collect(),
        );
        let phone_country = stored.text(SettingKey::GeneralPhoneCountry);
        Ok(OrgSettings {
            timezone: stored.text(SettingKey::GeneralTimezone),
            default_locale: stored.text(SettingKey::GeneralDefaultLocale),
            phone_prefix: dialing_code(&phone_country).unwrap_or_default().to_owned(),
            phone_country,
            default_theme: stored.text(SettingKey::AppearanceDefaultTheme),
            password_min_length: u32::try_from(stored.integer(SettingKey::AuthPasswordMinLength)).unwrap_or(12),
            two_factor_required: stored
                .get(SettingKey::AuthTwoFactorRequired)
                .as_bool()
                .unwrap_or_default(),
            invitation_ttl_days: stored.integer(SettingKey::AuthInvitationTtlDays),
            session_idle_minutes: stored.integer(SettingKey::AuthSessionIdleMinutes),
        })
    }
}
