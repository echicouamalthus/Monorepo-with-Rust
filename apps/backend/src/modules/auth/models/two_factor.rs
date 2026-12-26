use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::time::Timestamp;

/// Le secret TOTP d'un compte (D-053). La 2FA est active quand `confirmed_at` est renseigné.
#[model(table = "two_factor_secrets")]
pub struct TwoFactorSecret {
    pub id: u64,
    pub user_id: u64,
    /// Le secret en Base32, chiffré en base avec la clé de l'application (SEC-05).
    #[serde(skip)]
    pub secret_encrypted: Encrypted<String>,
    pub confirmed_at: Option<Timestamp>,
    pub last_used_step: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Un code de secours, gardé en empreinte (SEC-06) et utilisable une seule fois (CA-06).
#[model(table = "two_factor_recovery_codes")]
pub struct RecoveryCode {
    pub id: u64,
    pub user_id: u64,
    #[serde(skip)]
    pub code_hash: String,
    pub used_at: Option<Timestamp>,
}
