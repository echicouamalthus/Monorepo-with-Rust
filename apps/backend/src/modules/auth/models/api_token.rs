use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use super::User;

/// Jeton d'API d'un appareil (mobile). Seul le hash SHA-256 (hex) est stocké.
#[model]
pub struct ApiToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub device: Option<String>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl ApiToken {
    pub fn hash(plain: &str) -> String {
        hex::encode(Sha256::digest(plain.as_bytes()))
    }

    /// Nouveau jeton en clair, renvoyé une seule fois au client.
    pub fn generate_plain() -> String {
        laravel::str::random(64)
    }
}
