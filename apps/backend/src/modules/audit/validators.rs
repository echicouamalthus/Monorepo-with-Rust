/// `GET /admin/audit?search=…&actor=…&action=…&period=…&page=…` (S50), repris par l'export
/// (M50) avec `ip` (inclure les adresses IP).
#[laravel::query]
#[derive(specta::Type)]
pub struct AuditFilters {
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub search: Option<String>,
    /// L'identifiant d'une personne, ou `system`.
    #[validate(max_length(20).message("core.validation.max_length?max=:max"))]
    pub actor: Option<String>,
    /// Une famille de codes (`roles`, `logins`…).
    #[validate(max_length(20).message("core.validation.max_length?max=:max"))]
    pub action: Option<String>,
    /// Le nombre de jours (`7`, `30`, `90`, `365`).
    #[validate(max_length(5).message("core.validation.max_length?max=:max"))]
    pub period: Option<String>,
    /// Export : `0` retire la colonne des adresses IP.
    #[validate(max_length(1).message("core.validation.max_length?max=:max"))]
    pub ip: Option<String>,
}
