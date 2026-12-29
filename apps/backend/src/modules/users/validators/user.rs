use crate::modules::auth::UserStatus;

/// `GET /admin/users?search=...&roles=3,5&status=active,suspended&page=...`
#[laravel::query]
#[derive(specta::Type)]
pub struct UserFilters {
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub search: Option<String>,
    /// Ids des rôles séparés par des virgules (« Filtre Rôles », choix multiple) ; absent : tous.
    #[validate(max_length(200).message("core.validation.max_length?max=:max"))]
    pub roles: Option<String>,
    /// Codes de statut séparés par des virgules ; absent : tous.
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub status: Option<String>,
    /// Ids des équipes séparés par des virgules ; absent : toutes.
    #[validate(max_length(200).message("core.validation.max_length?max=:max"))]
    pub teams: Option<String>,
}

fn ids(list: Option<&str>) -> Vec<u64> {
    list.unwrap_or_default()
        .split(',')
        .filter_map(|id| id.trim().parse().ok())
        .collect()
}

impl UserFilters {
    /// Les ids lisibles de `roles` ; le reste est ignoré.
    pub fn role_ids(&self) -> Vec<u64> {
        ids(self.roles.as_deref())
    }

    /// Les ids lisibles de `teams` ; le reste est ignoré.
    pub fn team_ids(&self) -> Vec<u64> {
        ids(self.teams.as_deref())
    }

    /// Les statuts connus de `status`, dans l'ordre du filtre ; un code inconnu est ignoré.
    pub fn statuses(&self) -> Vec<UserStatus> {
        let codes: Vec<&str> = self
            .status
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .collect();
        UserStatus::ALL
            .into_iter()
            .filter(|status| codes.contains(&status.code()))
            .collect()
    }
}

/// `GET /admin/users/lookup?q=...` : la recherche Ctrl K.
#[laravel::query]
#[derive(specta::Type)]
pub struct PeopleLookup {
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub q: Option<String>,
}
