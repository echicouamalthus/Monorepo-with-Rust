//! Formulaires de la fiche utilisateur (S21, M21, M24).

use crate::modules::auth::{Role, User};
use crate::modules::settings::ReferenceValue;
use crate::modules::users::policies::UserPolicy;

/// M28 : édition en ligne du profil. Les champs vides des listes valent « non renseigné ».
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct UpdateProfile {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        label = "prénom"
    )]
    pub first_name: String,
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        label = "nom"
    )]
    pub last_name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("core.validation.required"),
        email.message("core.validation.email"),
        max_length(255).message("core.validation.max_length?max=:max"),
        unique(User::email, ignore = route("user")).message("users.user.email_taken"),
        label = "email"
    )]
    pub email: String,
    /// Format international (RG-26) ; les espaces sont retirés avant l'enregistrement.
    #[validate(
        regex(r"\A\+[1-9][0-9 ]{7,18}\z").message("users.profile.phone_format"),
        label = "téléphone"
    )]
    pub phone: Option<String>,
    #[validate(one_of("fr", "en").message("core.validation.one_of"))]
    pub locale: Option<String>,
    #[validate(timezone.message("users.profile.timezone_invalid"))]
    pub timezone: Option<String>,
    #[validate(exists(ReferenceValue::id).message("core.validation.exists"))]
    #[specta(type = Option<specta_typescript::Number>)]
    pub job_title_id: Option<u64>,
    #[validate(exists(ReferenceValue::id).message("core.validation.exists"))]
    #[specta(type = Option<specta_typescript::Number>)]
    pub site_id: Option<u64>,
    #[validate(exists(User::id).message("core.validation.exists"))]
    #[specta(type = Option<specta_typescript::Number>)]
    pub manager_id: Option<u64>,
}

/// S60 « Mon profil » : ce que chacun modifie lui-même (D-087). L'adresse, le poste, le site
/// et le responsable restent l'affaire d'un administrateur.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authenticated)]
pub struct UpdateOwnProfile {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        label = "prénom"
    )]
    pub first_name: String,
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        label = "nom"
    )]
    pub last_name: String,
    #[validate(
        regex(r"\A\+[1-9][0-9 ]{7,18}\z").message("users.profile.phone_format"),
        label = "téléphone"
    )]
    pub phone: Option<String>,
    #[validate(one_of("fr", "en").message("core.validation.one_of"))]
    pub locale: Option<String>,
    #[validate(timezone.message("users.profile.timezone_invalid"))]
    pub timezone: Option<String>,
}

/// M21 : suspendre un compte. `reactivation` : `manual` ou un délai proposé par le serveur.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(UserPolicy::suspend, route("user")))]
pub struct SuspendUser {
    #[validate(
        required.message("core.validation.required"),
        exists(ReferenceValue::id).message("core.validation.exists"),
        label = "motif"
    )]
    #[specta(type = specta_typescript::Number)]
    pub reason_id: u64,
    #[validate(
        required.message("core.validation.required"),
        one_of("manual", "days_7", "days_30", "days_90").message("core.validation.one_of")
    )]
    pub reactivation: String,
    #[validate(max_length(1000).message("core.validation.max_length?max=:max"))]
    pub comment: Option<String>,
    /// « Prévenir par email » : l'avis part dans la langue du compte.
    #[serde(default)]
    pub notify: bool,
}

/// M24 : ajouter un rôle direct.
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(UserPolicy::assign_roles, route("user")))]
pub struct AssignRole {
    #[validate(
        bail,
        required.message("users.roles.choose"),
        max_items(50).message("core.validation.max_items?max=:max"),
        each(exists(Role::id).message("core.validation.exists")),
        label = "rôles"
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub role_ids: Vec<u64>,
}
