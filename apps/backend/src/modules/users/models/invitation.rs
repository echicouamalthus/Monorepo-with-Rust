//! Les invitations (RG-02, RG-15). Le compte `invited` existe déjà : l'invitation porte le lien.

use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use specta::Type;

/// Transitions de 05 §7 : `pending` → `accepted`, `expired` ou `revoked`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum InvitationStatus {
    Pending,
    Accepted,
    Expired,
    Revoked,
}

impl InvitationStatus {
    pub const ALL: [InvitationStatus; 4] = [Self::Pending, Self::Expired, Self::Accepted, Self::Revoked];

    pub fn code(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Accepted => "accepted",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Self::Pending => "users.invitation_status.pending",
            Self::Accepted => "users.invitation_status.accepted",
            Self::Expired => "users.invitation_status.expired",
            Self::Revoked => "users.invitation_status.revoked",
        }
    }
}

#[model]
pub struct Invitation {
    pub id: u64,
    pub user_id: u64,
    pub email: String,
    /// SHA-256 du jeton, en hexadécimal (SEC-06) : le jeton en clair n'est que dans l'e-mail.
    #[serde(skip)]
    pub token_hash: String,
    #[default]
    pub status: InvitationStatus,
    pub invited_by: Option<u64>,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Validité d'un lien (`auth.invitation_ttl_days`, D-050) tant que le module `settings` ne la
/// propose pas.
pub const INVITATION_TTL_DAYS: i64 = 7;

impl Invitation {
    pub fn hash(token: &str) -> String {
        hex::encode(Sha256::digest(token.as_bytes()))
    }

    /// Un nouveau jeton en clair (48 lettres et chiffres) et son empreinte.
    pub fn new_token() -> (String, String) {
        let token = laravel::str::random(48);
        let hash = Self::hash(&token);
        (token, hash)
    }

    pub async fn find_by_token(token: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::token_hash.eq(Self::hash(token))).await
    }

    /// L'invitation en attente d'un compte, s'il en a une.
    pub async fn pending_for(user_id: u64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::user_id.eq(user_id) & Self::status.eq(InvitationStatus::Pending))
            .first()
            .await
    }

    /// En attente et pas encore échue : le lien fonctionne.
    pub fn is_open(&self) -> bool {
        self.status == InvitationStatus::Pending && self.expires_at > laravel::now().timestamp()
    }
}
