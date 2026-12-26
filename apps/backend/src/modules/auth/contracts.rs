//! Contrats du module `auth` (voir `core::contracts`).

use serde::{Deserialize, Serialize};
use specta::Type;
use specta_typescript::Number;

use super::validators::{
    ApiLogin, ChangeTemporaryPassword, ConfirmPassword, ConfirmTwoFactor, ForgotPassword, ResetPassword,
    TwoFactorChallenge, UpdateOwnPassword, WebLogin,
};
use crate::modules::core::contracts::{Contracts, PageProps};

/// L'utilisateur connecté, tel que le voient toutes les pages (prop partagée `user`) et l'API.
#[derive(Debug, Clone, Serialize, Type)]
pub struct SharedUser {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub email: String,
    /// Sous le nom dans la topbar (« Admin ») : son rôle principal.
    pub role: Option<String>,
    /// Photo de profil (`/storage/avatars/…`) ; null : les initiales.
    pub avatar_url: Option<String>,
    /// Son équipe (« Équipe Technique » sur l'accueil, bandeau M90) ; valeur de la maquette
    /// jusqu'aux équipes (U4, D-116), remplie par les props partagées.
    pub team: Option<String>,
}

/// `auth/login` : rien en plus des props partagées.
#[derive(Debug, Default, Serialize, Type)]
pub struct LoginProps {}

impl PageProps for LoginProps {
    const COMPONENT: &'static str = "auth/login";
}

/// `auth/two_factor_challenge` (S02) : rien en plus des props partagées.
#[derive(Debug, Default, Serialize, Type)]
pub struct TwoFactorChallengeProps {}

impl PageProps for TwoFactorChallengeProps {
    const COMPONENT: &'static str = "auth/two_factor_challenge";
}

/// L'adresse saisie sur S03, pour « Renvoyer le lien », et sa forme masquée affichée.
#[derive(Debug, Serialize, Type)]
pub struct ForgotSent {
    pub email: String,
    pub masked: String,
}

/// `auth/forgot_password` (S03) : `sent` fait passer la page à « Lien envoyé ».
#[derive(Debug, Serialize, Type)]
pub struct ForgotPasswordProps {
    pub sent: Option<ForgotSent>,
}

impl PageProps for ForgotPasswordProps {
    const COMPONENT: &'static str = "auth/forgot_password";
}

/// Une activation de la 2FA en cours : le QR code (SVG) et la clé pour la saisie manuelle.
/// Aussi le flash `two_factor_setup` de M61.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TwoFactorSetup {
    pub secret: String,
    pub qr_svg: String,
    /// Le sélecteur « Méthode » (D-118) : l'application seule est active, les autres sont
    /// annoncées « Bientôt ».
    pub methods: Vec<TwoFactorMethod>,
}

/// Une méthode de 2FA du sélecteur ; `soon` : visible mais pas encore disponible (D-116).
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TwoFactorMethod {
    pub value: String,
    pub label: String,
    pub icon: String,
    pub soon: bool,
}

/// `auth/two_factor_setup` (S06) : l'activation en cours, ou les codes de secours qui viennent
/// d'être remis (étape 3) ; `home` est l'espace où mène « Terminer ».
#[derive(Debug, Serialize, Type)]
pub struct TwoFactorSetupProps {
    pub setup: Option<TwoFactorSetup>,
    pub recovery_codes: Vec<String>,
    pub home: String,
}

impl PageProps for TwoFactorSetupProps {
    const COMPONENT: &'static str = "auth/two_factor_setup";
}

/// Un mot de passe temporaire, montré une seule fois (E24, D-114).
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct IssuedPassword {
    pub name: String,
    pub email: String,
    pub password: String,
}

/// Le flash `passwords` lu par E24 : `created` après S25, `reset` après M23.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct IssuedPasswords {
    pub context: String,
    pub items: Vec<IssuedPassword>,
    /// Libellés des rôles attribués (« Rôles Comptable et Lecteur ») ; vide après M23.
    pub roles: Vec<String>,
    /// Après M23 : le nombre de sessions déconnectées (E24 « Ses 2 sessions ont été déconnectées »).
    #[specta(type = Option<specta_typescript::Number>)]
    pub signed_out: Option<u64>,
}

/// `auth/password_change` (S07) : le nom à confirmer, l'adresse en lecture seule.
#[derive(Debug, Serialize, Type)]
pub struct PasswordChangeProps {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
}

impl PageProps for PasswordChangeProps {
    const COMPONENT: &'static str = "auth/password_change";
}

/// `auth/reset_password` (S04) : le jeton et l'adresse du lien ; `valid` est faux pour un lien
/// expiré, déjà utilisé ou remplacé.
#[derive(Debug, Serialize, Type)]
pub struct ResetPasswordProps {
    pub token: String,
    pub email: String,
    pub valid: bool,
}

impl PageProps for ResetPasswordProps {
    const COMPONENT: &'static str = "auth/reset_password";
}

/// Réponse de `POST /api/auth/login`.
#[derive(Debug, Serialize, Type)]
pub struct IssuedToken {
    /// Le jeton en clair : il n'est montré qu'une fois.
    pub token: String,
    pub user: SharedUser,
}

/// Réponse de `GET /api/me`.
#[derive(Debug, Serialize, Type)]
pub struct Me {
    pub user: SharedUser,
    pub is_super: bool,
    pub capabilities: Vec<String>,
}

pub fn register(contracts: &mut Contracts) {
    contracts
        .page::<LoginProps>()
        .page::<PasswordChangeProps>()
        .page::<ResetPasswordProps>()
        .page::<TwoFactorChallengeProps>()
        .page::<ForgotPasswordProps>()
        .page::<TwoFactorSetupProps>()
        .add::<TwoFactorSetup>()
        .add::<TwoFactorMethod>()
        .add::<TwoFactorChallenge>()
        .add::<ConfirmTwoFactor>()
        .add::<ConfirmPassword>()
        .add::<ForgotPassword>()
        .add::<UpdateOwnPassword>()
        .add::<IssuedPasswords>()
        .add::<ChangeTemporaryPassword>()
        .add::<ResetPassword>()
        .add::<SharedUser>()
        .add::<WebLogin>()
        .add::<ApiLogin>()
        .add::<IssuedToken>()
        .add::<Me>();
}
