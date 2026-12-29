//! S25 (inviter ou créer les comptes), S27 (filtres), S05 (accepter), M23 (réinitialiser), M64 (2FA).

use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};

use crate::modules::auth::Role;
use crate::modules::auth::validators::length_rule;
use crate::modules::teams::models::Team;
use crate::modules::users::policies::UserPolicy;

/// Une adresse de S25 et son téléphone mobile facultatif (D-106).
#[laravel::input]
#[derive(specta::Type)]
pub struct InviteEntry {
    #[transform(lowercase)]
    #[validate(
        required.message("core.validation.required"),
        email.message("core.validation.email"),
        max_length(255).message("core.validation.max_length?max=:max"),
        label = "email"
    )]
    pub email: String,
    /// Format international (RG-26) ; les espaces sont retirés avant l'enregistrement.
    #[validate(
        regex(r"\A\+[1-9][0-9 ]{7,18}\z").message("users.profile.phone_format"),
        label = "téléphone"
    )]
    pub phone: Option<String>,
}

/// S25 : `invite` envoie un lien par e-mail ; `create` crée les comptes avec un mot de passe
/// temporaire, affiché une seule fois (E24, D-113).
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(UserPolicy::invite))]
pub struct InviteUsers {
    #[validate(
        required.message("core.validation.required"),
        one_of("invite", "create").message("core.validation.one_of")
    )]
    pub mode: String,
    #[validate(
        bail,
        required.message("users.invite.emails_required"),
        max_items(50).message("core.validation.max_items?max=:max"),
        label = "emails"
    )]
    pub entries: Vec<InviteEntry>,
    #[serde(default)]
    #[validate(
        bail,
        max_items(20).message("core.validation.max_items?max=:max"),
        each(exists(Role::id).message("core.validation.exists")),
        label = "rôles"
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub role_ids: Vec<u64>,
    /// L'équipe que rejoignent les comptes (facultative).
    #[validate(exists(Team::id).message("core.validation.exists"), label = "équipe")]
    #[specta(type = Option<specta_typescript::Number>)]
    pub team_id: Option<u64>,
}

/// `GET /admin/users/invitations?search=...&status=...`
#[laravel::query]
#[derive(specta::Type)]
pub struct InvitationFilters {
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub search: Option<String>,
    #[validate(
        one_of("open", "all", "pending", "expired", "accepted", "revoked").message("core.validation.one_of")
    )]
    pub status: Option<String>,
}

/// S05 : l'invité confirme son nom et choisit son mot de passe.
#[laravel::input]
#[derive(specta::Type)]
pub struct AcceptInvitation {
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
        confirmed.message("auth.password.mismatch"),
        label = "mot de passe"
    )]
    #[specta(type = String)]
    pub password: Password,
}

/// M23 : `link` envoie un lien par e-mail (S04) ; `temporary` remplace le mot de passe par un
/// mot de passe temporaire affiché une seule fois (E24, D-114).
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(UserPolicy::reset_password, route("user")))]
pub struct ResetUserPassword {
    #[validate(
        required.message("core.validation.required"),
        one_of("link", "temporary").message("core.validation.one_of")
    )]
    pub method: String,
    /// Fermer ses sessions et ses jetons tout de suite.
    #[serde(default)]
    pub sign_out: bool,
    /// « Réinitialiser aussi la double authentification » (D-121), avec `users.reset_two_factor`.
    #[serde(default)]
    pub reset_two_factor: bool,
}

/// M64 : réinitialiser la double authentification d'un compte (D-121).
#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(UserPolicy::reset_two_factor, route("user")))]
pub struct ResetUserTwoFactor {
    /// Fermer ses sessions et ses jetons tout de suite (coché par défaut).
    #[serde(default)]
    pub sign_out: bool,
}

impl ValidatesRequest for AcceptInvitation {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field("password", [length_rule().await?]))
    }
}
