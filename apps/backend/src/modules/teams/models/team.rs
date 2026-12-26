use laravel::model::model;
use laravel::time::Timestamp;

/// Une équipe (05 §3.3) : ses membres héritent de son rôle par défaut (RG-07).
#[model(table = "teams")]
pub struct Team {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    /// Le dessin de `icon`, copié depuis Iconify à l'enregistrement (D-122).
    pub icon_svg: Option<String>,
    pub default_role_id: Option<u64>,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// L'appartenance d'un compte à une équipe ; `is_lead` pour son responsable.
#[model(table = "team_user")]
pub struct TeamMember {
    pub id: u64,
    pub team_id: u64,
    pub user_id: u64,
    #[default]
    pub is_lead: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Team {
    /// Le nom tel qu'on le recopie pour supprimer l'équipe (M34, RG-11).
    pub fn confirmation(&self) -> String {
        self.name.to_uppercase()
    }

    /// Une équipe dont le nom, sans tenir compte de la casse, est déjà pris (ERR-040).
    pub async fn name_taken(name: &str, except: Option<u64>) -> laravel::Result<bool> {
        let wanted = name.trim().to_lowercase();
        Ok(Team::query()
            .get()
            .await?
            .iter()
            .any(|team| Some(team.id) != except && team.name.to_lowercase() == wanted))
    }

    pub async fn members(&self) -> laravel::Result<Vec<TeamMember>> {
        TeamMember::query()
            .filter(TeamMember::team_id.eq(self.id))
            .order_by(TeamMember::created_at.asc())
            .order_by(TeamMember::id.asc())
            .get()
            .await
    }

    pub async fn lead(&self) -> laravel::Result<Option<TeamMember>> {
        TeamMember::query()
            .filter(TeamMember::team_id.eq(self.id) & TeamMember::is_lead.eq(true))
            .first()
            .await
    }
}
