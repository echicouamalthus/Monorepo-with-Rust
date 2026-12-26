use laravel::model::model;
use laravel::time::Timestamp;

/// Une session web (table du pilote `database`). Lue par l'onglet Sessions (S23) ; la supprimer
/// déconnecte l'appareil. Le contenu (`payload`) n'est jamais lu ici.
#[model(table = "sessions")]
pub struct SessionRecord {
    pub id: String,
    pub user_id: Option<u64>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub last_activity: Timestamp,
}
