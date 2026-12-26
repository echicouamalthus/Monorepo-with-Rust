//! S07 (mot de passe temporaire à remplacer) et S04 (nouveau mot de passe depuis un lien).

use laravel::hash::Password;
use specta::Type;

/// Corps de `PUT /password/change` (S07) : le nom se confirme en même temps (D-114).
#[laravel::input]
#[derive(Type)]
#[validate(authenticated)]
pub struct ChangeTemporaryPassword {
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
        required.message("core.validation.required"),
        password(min = 12).message("auth.password.too_short?min=12"),
        confirmed.message("auth.password.mismatch"),
        label = "mot de passe"
    )]
    #[specta(type = String)]
    pub password: Password,
}

/// Corps de `POST /reset-password` (S04) : le jeton et l'adresse viennent du lien.
#[laravel::input]
#[derive(Type)]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required.message("auth.reset.invalid"))]
    pub token: String,
    #[transform(lowercase)]
    #[validate(
        required.message("core.validation.required"),
        email.message("core.validation.email"),
        label = "email"
    )]
    pub email: String,
    #[validate(
        required.message("core.validation.required"),
        password(min = 12).message("auth.password.too_short?min=12"),
        confirmed.message("auth.password.mismatch"),
        label = "mot de passe"
    )]
    #[specta(type = String)]
    pub password: Password,
}

/// `GET /reset-password/{token}?email=…`
#[laravel::query]
pub struct ResetLink {
    #[default]
    pub email: String,
}

/// Corps de `POST /forgot-password` (S03) : la réponse est la même que l'adresse existe ou non.
#[laravel::input]
#[derive(Type)]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(
        required.message("core.validation.required"),
        email.message("core.validation.email"),
        label = "email"
    )]
    pub email: String,
}

/// Corps de `PUT /account/password` (M63) : le mot de passe actuel d'abord.
#[laravel::input]
#[derive(Type)]
#[validate(authenticated)]
pub struct UpdateOwnPassword {
    #[validate(
        required.message("core.validation.required"),
        current_password.message("auth.password.current_wrong"),
        label = "mot de passe actuel"
    )]
    #[specta(type = String)]
    pub current_password: Password,
    #[validate(
        required.message("core.validation.required"),
        password(min = 12).message("auth.password.too_short?min=12"),
        confirmed.message("auth.password.mismatch"),
        label = "mot de passe"
    )]
    #[specta(type = String)]
    pub password: Password,
}

/// Le mot de passe actuel, demandé avant de régénérer les codes de secours ou de désactiver
/// la 2FA (M62).
#[laravel::input]
#[derive(Type)]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(
        required.message("core.validation.required"),
        current_password.message("auth.password.current_wrong"),
        label = "mot de passe"
    )]
    #[specta(type = String)]
    pub password: Password,
}
