//! Messages en français : Laravel Rust 0.2 n'a pas de réglage de langue, et `.message(..)`
//! n'accepte qu'un texte littéral.

use laravel::hash::Password;
use specta::Type;

/// Corps de `POST /login` (page de connexion).
#[laravel::input]
#[derive(Type)]
#[validate(anyone)]
pub struct WebLogin {
    #[transform(lowercase)]
    #[validate(
        required.message("core.validation.required"),
        email.message("core.validation.email"),
        label = "email"
    )]
    pub email: String,
    #[validate(required.message("core.validation.required"), label = "mot de passe")]
    #[specta(type = String)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

/// Corps de `POST /api/auth/login`.
#[laravel::input]
#[derive(Type)]
#[validate(anyone)]
pub struct ApiLogin {
    #[transform(lowercase)]
    #[validate(
        required.message("core.validation.required"),
        email.message("core.validation.email"),
        label = "email"
    )]
    pub email: String,
    #[validate(required.message("core.validation.required"), label = "mot de passe")]
    #[specta(type = String)]
    pub password: Password,
    #[validate(
        required.message("core.validation.required"),
        max_length(255).message("core.validation.max_length?max=:max"),
        label = "nom de l'appareil"
    )]
    pub device_name: String,
}
