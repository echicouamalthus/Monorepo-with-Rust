use crate::modules::auth::Role;
use crate::modules::rbac::policies::RolePolicy;

/// M40 « Nouveau rôle » : un rôle vide, ou la copie des droits d'un rôle existant. Le nom
/// technique se déduit du nom affiché.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(RolePolicy::manage))]
pub struct StoreRole {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        unique(Role::label).message("rbac.role.label_taken"),
        label = "nom du rôle"
    )]
    pub label: String,
    #[validate(max_length(500).message("core.validation.max_length?max=:max"), label = "description")]
    pub description: Option<String>,
    /// Le rôle à copier ; absent : un rôle vide.
    #[specta(type = Option<specta_typescript::Number>)]
    pub source_role_id: Option<u64>,
}

/// Un droit coché dans l'éditeur, avec la portée de sa ligne.
#[laravel::input]
#[derive(specta::Type)]
pub struct PermissionInput {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        label = "permission"
    )]
    pub capability: String,
    #[validate(
        required.message("core.validation.required"),
        one_of("own", "team", "all").message("core.validation.one_of"),
        label = "portée"
    )]
    pub scope: String,
}

/// S41 « Enregistrer » : nom, description et la liste complète des droits cochés.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(RolePolicy::update, route("role")))]
pub struct UpdateRole {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        unique(Role::label, ignore = route("role")).message("rbac.role.label_taken"),
        label = "nom du rôle"
    )]
    pub label: String,
    #[validate(max_length(500).message("core.validation.max_length?max=:max"), label = "description")]
    pub description: Option<String>,
    /// « Exige la double authentification » (D-117).
    #[serde(default)]
    pub requires_two_factor: bool,
    #[serde(default)]
    #[validate(max_items(200).message("core.validation.max_items?max=:max"), label = "permissions")]
    pub permissions: Vec<PermissionInput>,
}

/// M41 « Dupliquer » : droits et portées copiés, aucun titulaire.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(RolePolicy::manage))]
pub struct DuplicateRole {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        unique(Role::label).message("rbac.role.label_taken"),
        label = "nom de la copie"
    )]
    pub label: String,
    #[serde(default)]
    pub copy_description: bool,
}

/// `GET /admin/roles/compare?a=…&b=…` (S42).
#[laravel::query]
#[derive(specta::Type)]
pub struct CompareRoles {
    #[validate(max_length(20).message("core.validation.max_length?max=:max"))]
    pub a: Option<String>,
    #[validate(max_length(20).message("core.validation.max_length?max=:max"))]
    pub b: Option<String>,
}

/// `GET /admin/roles?search=…&kind=system|custom&page=…` (S40) : recherche et filtre Type.
#[laravel::query]
#[derive(specta::Type)]
pub struct RoleFilters {
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub search: Option<String>,
    /// `system` ou `custom` ; absent ou inconnu : tous les rôles.
    #[validate(max_length(20).message("core.validation.max_length?max=:max"))]
    pub kind: Option<String>,
}
