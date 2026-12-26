//! Ce que le module `users` ajoute à un compte : profil, suspensions, désactivations.

use laravel::model::model;
use laravel::time::Timestamp;

/// Poste, site et responsable hiérarchique (D-091). Une ligne au plus par compte.
#[model]
pub struct UserProfile {
    #[key]
    pub user_id: u64,
    pub job_title_id: Option<u64>,
    pub site_id: Option<u64>,
    pub manager_id: Option<u64>,
}

impl UserProfile {
    pub async fn of(user_id: u64) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::user_id.eq(user_id)).first().await
    }
}

/// Une suspension (RG-14). En cours tant qu'elle n'est pas levée et que sa fin n'est pas passée.
#[model]
pub struct Suspension {
    pub id: u64,
    pub user_id: u64,
    pub reason_id: u64,
    pub comment: Option<String>,
    pub starts_at: Timestamp,
    pub ends_at: Option<Timestamp>,
    pub suspended_by: Option<u64>,
    pub lifted_at: Option<Timestamp>,
    pub lifted_by: Option<u64>,
}

impl Suspension {
    /// La suspension non levée du compte, s'il y en a une.
    pub async fn current(user_id: u64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::user_id.eq(user_id) & Self::lifted_at.is_null())
            .order_by(Self::starts_at.desc())
            .first()
            .await
    }
}

/// Une désactivation (D-085), avec son motif de départ.
#[model]
pub struct Deactivation {
    pub id: u64,
    pub user_id: u64,
    pub reason_id: u64,
    pub comment: Option<String>,
    pub deactivated_at: Timestamp,
    pub deactivated_by: Option<u64>,
    pub reactivated_at: Option<Timestamp>,
    pub reactivated_by: Option<u64>,
}

impl Deactivation {
    pub async fn current(user_id: u64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::user_id.eq(user_id) & Self::reactivated_at.is_null())
            .order_by(Self::deactivated_at.desc())
            .first()
            .await
    }
}
