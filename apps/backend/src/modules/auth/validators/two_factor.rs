//! S02 (code demandé à la connexion), S06 et M61 (confirmation de l'activation).

use specta::Type;

/// Corps de `POST /two-factor-challenge` (S02) : un code de l'application, ou un code de
/// secours quand `recovery` est vrai.
#[laravel::input]
#[derive(Type)]
#[validate(anyone)]
pub struct TwoFactorChallenge {
    #[validate(
        required.message("core.validation.required"),
        max_length(32).message("core.validation.max_length?max=:max"),
        label = "code"
    )]
    pub code: String,
    #[serde(default)]
    pub recovery: bool,
    /// « Faire confiance à cet appareil pendant 30 jours ».
    #[serde(default)]
    pub trust: bool,
}

/// Corps de `POST /two-factor/confirmation` : le premier code affiché par l'application.
#[laravel::input]
#[derive(Type)]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(
        required.message("core.validation.required"),
        max_length(16).message("core.validation.max_length?max=:max"),
        label = "code"
    )]
    pub code: String,
}
