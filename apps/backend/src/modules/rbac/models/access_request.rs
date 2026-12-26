use laravel::model::model;
use laravel::time::Timestamp;

/// Une demande d'accès (D-045) : `sent` tant qu'elle n'est pas traitée, puis `granted` (un
/// rôle a été attribué) ou `refused`.
#[model(table = "access_requests")]
pub struct AccessRequest {
    pub id: u64,
    pub user_id: u64,
    pub capability: Option<String>,
    pub path: String,
    pub screen: Option<String>,
    pub message: Option<String>,
    pub status: String,
    pub handled_by: Option<u64>,
    pub granted_role_id: Option<u64>,
    pub response_message: Option<String>,
    pub handled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
