//! Activer (S06, M61), régénérer les codes de secours et désactiver (M62) la double
//! authentification de son propre compte.

use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::auth::contracts::{TwoFactorSetup, TwoFactorSetupProps};
use crate::modules::auth::controllers::passwords::space_of;
use crate::modules::auth::two_factor;
use crate::modules::auth::validators::{ConfirmPassword, ConfirmTwoFactor};
use crate::modules::core::audit::Origin;
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;
use crate::modules::core::settings;

/// Le flash des codes de secours, montrés une seule fois.
pub const RECOVERY_CODES_KEY: &str = "recovery_codes";

/// « JBSW Y3DP EHPK 3PXP » : la saisie manuelle par groupes de quatre.
fn grouped(secret: &str) -> String {
    secret
        .as_bytes()
        .chunks(4)
        .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

async fn setup_of(user: &User) -> laravel::Result<Option<TwoFactorSetup>> {
    let Some(secret) = two_factor::pending_secret(user).await? else {
        return Ok(None);
    };
    Ok(Some(TwoFactorSetup {
        qr_svg: two_factor::qr_svg(user, &secret)?,
        secret: grouped(&secret),
        methods: two_factor::methods(),
    }))
}

/// `GET /two-factor/setup` (S06) : la 2FA exigée par un rôle (D-117), en trois étapes.
/// Une fois active, la page ne sert plus qu'à montrer les codes de secours qui viennent d'être remis.
pub async fn setup(Authenticated(me): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let recovery_codes = session.get::<Vec<String>>(RECOVERY_CODES_KEY).unwrap_or_default();
    let enabled = two_factor::is_enabled(&me).await?;
    if enabled && recovery_codes.is_empty() {
        return Ok(Redirect::to(space_of(&me).await?).into_response());
    }
    let setup = if enabled { None } else { setup_of(&me).await? };
    Ok(contracts::render(TwoFactorSetupProps {
        setup,
        recovery_codes,
        home: space_of(&me).await?.to_owned(),
    })
    .into_response())
}

/// `POST /two-factor` (M61, étape 1) : le QR code d'une activation, nouvelle ou reprise.
pub async fn store(Authenticated(me): Authenticated<User>) -> laravel::Result<Redirect> {
    match setup_of(&me).await? {
        Some(setup) => Ok(Redirect::back().with("two_factor_setup", setup)),
        None => Ok(Redirect::back()),
    }
}

/// `POST /two-factor/confirmation` (S06 et M61, étape 2) : le premier code active la 2FA et
/// remet dix codes de secours.
pub async fn confirm(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let Some(codes) = two_factor::confirm(&me, &input.code).await? else {
        invalid!(code => "auth.two_factor.invalid_code");
    };
    Origin::from_request(&request, Some(me.id))
        .entry("user.two_factor_enabled")
        .target("user", me.id)
        .record()
        .await?;
    Ok(Redirect::back().with(RECOVERY_CODES_KEY, codes))
}

/// `POST /two-factor/recovery-codes` (M62) : dix nouveaux codes, les anciens cessent de servir.
pub async fn regenerate(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<ConfirmPassword>,
) -> laravel::Result<Redirect> {
    let (_, request) = form.into_parts();
    if !two_factor::is_enabled(&me).await? {
        laravel::abort!(409, "auth.two_factor.not_enabled");
    }
    let codes = two_factor::regenerate_recovery_codes(&me).await?;
    Origin::from_request(&request, Some(me.id))
        .entry("user.recovery_codes_regenerated")
        .target("user", me.id)
        .record()
        .await?;
    Ok(Redirect::back().with(RECOVERY_CODES_KEY, codes))
}

/// `DELETE /two-factor` (M62) : refusé quand l’organisation (RG-17) ou un rôle du compte (D-117) exige la 2FA.
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<ConfirmPassword>,
) -> laravel::Result<Redirect> {
    let (_, request) = form.into_parts();
    if settings::current().await?.two_factor_required {
        laravel::abort!(403, "auth.two_factor.required_by_org");
    }
    if let Some(role) = two_factor::required_by(&me).await? {
        laravel::abort!(
            403,
            message("auth.two_factor.required_by_role", &[("role", role.as_str())])
        );
    }
    two_factor::disable(&me).await?;
    Origin::from_request(&request, Some(me.id))
        .entry("user.two_factor_disabled")
        .target("user", me.id)
        .after(json!({ "method": "password" }))
        .record()
        .await?;
    Ok(Redirect::back().with("status", "auth.two_factor.disabled"))
}
