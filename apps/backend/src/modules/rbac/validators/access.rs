use crate::modules::rbac::policies::RolePolicy;

/// M06 « Envoyer la demande » depuis l'écran 403 : le droit et l'écran viennent du prop
/// `denied`, le message est facultatif.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authenticated)]
pub struct StoreAccessRequest {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max")
    )]
    pub capability: String,
    #[validate(
        required.message("core.validation.required"),
        max_length(500).message("core.validation.max_length?max=:max")
    )]
    pub path: String,
    #[validate(max_length(200).message("core.validation.max_length?max=:max"))]
    pub screen: Option<String>,
    #[validate(max_length(500).message("core.validation.max_length?max=:max"), label = "message")]
    pub message: Option<String>,
}

/// M45 « Accorder le rôle » : le rôle à attribuer, et un message facultatif au demandeur.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(RolePolicy::grant_access))]
pub struct GrantAccessRequest {
    #[validate(required.message("rbac.access.role_required"))]
    #[specta(type = specta_typescript::Number)]
    pub role_id: u64,
    #[validate(max_length(500).message("core.validation.max_length?max=:max"), label = "message")]
    pub message: Option<String>,
}

/// M45 « Refuser » : un message facultatif au demandeur.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(RolePolicy::manage))]
pub struct RefuseAccessRequest {
    #[validate(max_length(500).message("core.validation.max_length?max=:max"), label = "message")]
    pub message: Option<String>,
}

/// `GET /admin/roles/access-requests?tab=pending|handled&search=…&resource=…&page=…` (S43).
#[laravel::query]
#[derive(specta::Type)]
pub struct AccessRequestFilters {
    #[validate(max_length(20).message("core.validation.max_length?max=:max"))]
    pub tab: Option<String>,
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub search: Option<String>,
    /// La ressource du droit demandé (`audit.grid.log`), le filtre « Module ».
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub resource: Option<String>,
}
