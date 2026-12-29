//! Double authentification TOTP (D-034, D-053) : le secret et son QR code (S06, M61), la
//! vérification d'un code ou d'un code de secours (S02), la 2FA exigée par un rôle (D-117) et
//! le cookie « Faire confiance à cet appareil pendant 30 jours ».

use laravel::model::{create, update};
use laravel::time::Timestamp;
use qrcode::QrCode;
use qrcode::render::svg;
use sha2::{Digest, Sha256};
use totp_rs::{Builder, Secret, Totp};

use super::{RecoveryCode, TwoFactorSecret, User};
use crate::modules::core::settings;

/// Le nombre de codes de secours remis à l'activation (CA-06).
pub const RECOVERY_CODES: usize = 10;
/// Le cookie d'appareil de confiance, chiffré comme les autres cookies du groupe `web`.
pub const TRUSTED_COOKIE: &str = "two_factor_trusted";
/// La durée de confiance d'un appareil (S02).
pub const TRUSTED_DAYS: i64 = 30;
/// La connexion en attente du second facteur (S02), en session.
pub const PENDING_LOGIN_KEY: &str = "two_factor_login";

/// Sans 0, 1, I ni O : un code se recopie sans ambiguïté.
const ALPHABET: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";

/// Le secret d'un compte, confirmé ou non.
pub async fn secret_of(user: &User) -> laravel::Result<Option<TwoFactorSecret>> {
    TwoFactorSecret::first_where(TwoFactorSecret::user_id.eq(user.id)).await
}

/// La 2FA est active quand le secret est confirmé.
pub async fn is_enabled(user: &User) -> laravel::Result<bool> {
    Ok(secret_of(user)
        .await?
        .is_some_and(|secret| secret.confirmed_at.is_some()))
}

/// La 2FA est-elle exigée de ce compte : par toute l'organisation (`auth.two_factor_required`,
/// RG-17) ou par l'un de ses rôles (D-117) ?
pub async fn required(user: &User) -> laravel::Result<bool> {
    Ok(settings::current().await?.two_factor_required || required_by(user).await?.is_some())
}

/// Le premier rôle du compte qui exige la 2FA (D-117), pour le nommer dans S06 et M62.
pub async fn required_by(user: &User) -> laravel::Result<Option<String>> {
    Ok(user
        .roles()
        .get()
        .await?
        .into_iter()
        .find(|role| role.requires_two_factor)
        .map(|role| role.label))
}

/// Un secret en attente de confirmation : celui d'une activation commencée, sinon un nouveau.
/// Une 2FA déjà active n'est jamais remplacée ici.
pub async fn pending_secret(user: &User) -> laravel::Result<Option<String>> {
    match secret_of(user).await? {
        Some(secret) if secret.confirmed_at.is_some() => Ok(None),
        Some(secret) => Ok(Some(secret.secret_encrypted.to_string())),
        None => {
            let base32 = Secret::generate().to_base32();
            create!(TwoFactorSecret {
                user_id: user.id,
                secret_encrypted: base32.as_str(),
                confirmed_at: None::<Timestamp>,
                last_used_step: None::<i64>,
            })
            .await?;
            Ok(Some(base32))
        }
    }
}

fn totp(user: &User, base32: &str) -> laravel::Result<Totp> {
    let secret = Secret::try_from_base32(base32).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let issuer = laravel::config().app.name.replace(':', " ");
    Builder::new()
        .with_secret(secret)
        .with_account_name(user.email.replace(':', " "))
        .with_issuer(Some(issuer))
        .build()
        .map_err(|error| laravel::Error::msg(error.to_string()))
}

/// Le QR code `otpauth://` du secret, en SVG à insérer tel quel dans la page.
pub fn qr_svg(user: &User, base32: &str) -> laravel::Result<String> {
    let url = totp(user, base32)?
        .to_url()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let code = QrCode::new(url.as_bytes()).map_err(|error| laravel::Error::msg(error.to_string()))?;
    Ok(code
        .render::<svg::Color<'_>>()
        .min_dimensions(176, 176)
        .quiet_zone(false)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build())
}

/// « 123 456 » ou « 123456 » : les espaces ne comptent pas.
fn digits(code: &str) -> String {
    code.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Accepte un code TOTP une seule fois : le pas déjà utilisé est refusé (RFC 6238 §5.2).
async fn accept_totp(user: &User, secret: &mut TwoFactorSecret, code: &str) -> laravel::Result<bool> {
    let Some(step) = totp(user, &secret.secret_encrypted)?.check_current(&digits(code)) else {
        return Ok(false);
    };
    let step = i64::try_from(step).unwrap_or(i64::MAX);
    if secret.last_used_step.is_some_and(|last| step <= last) {
        return Ok(false);
    }
    update!(secret {
        last_used_step: Some(step)
    })
    .await?;
    Ok(true)
}

/// S06 étape 2 / M61 : le premier code valide confirme le secret et remet les codes de secours.
/// `None` si le code est faux ou qu'aucune activation n'est en cours.
pub async fn confirm(user: &User, code: &str) -> laravel::Result<Option<Vec<String>>> {
    let Some(mut secret) = secret_of(user).await? else {
        return Ok(None);
    };
    if secret.confirmed_at.is_some() || !accept_totp(user, &mut secret, code).await? {
        return Ok(None);
    }
    update!(secret {
        confirmed_at: Some(laravel::now().timestamp())
    })
    .await?;
    Ok(Some(regenerate_recovery_codes(user).await?))
}

/// S02 : un code de l'application, sinon (`recovery`) un code de secours, brûlé à l'usage.
pub async fn verify(user: &User, code: &str, recovery: bool) -> laravel::Result<bool> {
    if recovery {
        return use_recovery_code(user, code).await;
    }
    match secret_of(user).await? {
        Some(mut secret) if secret.confirmed_at.is_some() => accept_totp(user, &mut secret, code).await,
        _ => Ok(false),
    }
}

/// « 7kq2 m9xd » et « 7KQ2-M9XD » désignent le même code.
pub fn recovery_hash(code: &str) -> String {
    let normalized: String = code
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    hex::encode(Sha256::digest(normalized.as_bytes()))
}

async fn use_recovery_code(user: &User, code: &str) -> laravel::Result<bool> {
    let found = RecoveryCode::first_where(
        RecoveryCode::user_id.eq(user.id)
            & RecoveryCode::code_hash.eq(recovery_hash(code))
            & RecoveryCode::used_at.is_null(),
    )
    .await?;
    let Some(mut found) = found else {
        return Ok(false);
    };
    update!(found {
        used_at: Some(laravel::now().timestamp())
    })
    .await?;
    Ok(true)
}

fn new_recovery_code() -> String {
    let seed = laravel::str::random(8);
    let letters: String = seed
        .bytes()
        .map(|byte| char::from(ALPHABET[usize::from(byte) % ALPHABET.len()]))
        .collect();
    format!("{}-{}", &letters[..4], &letters[4..])
}

/// Remplace les codes de secours par dix nouveaux, renvoyés en clair une seule fois.
pub async fn regenerate_recovery_codes(user: &User) -> laravel::Result<Vec<String>> {
    RecoveryCode::query()
        .filter(RecoveryCode::user_id.eq(user.id))
        .delete()
        .await?;
    let mut codes = Vec::with_capacity(RECOVERY_CODES);
    for _ in 0..RECOVERY_CODES {
        let code = new_recovery_code();
        create!(RecoveryCode {
            user_id: user.id,
            code_hash: recovery_hash(&code),
            used_at: None::<Timestamp>,
        })
        .await?;
        codes.push(code);
    }
    Ok(codes)
}

/// Les codes de secours encore utilisables.
pub async fn remaining_recovery_codes(user: &User) -> laravel::Result<u64> {
    RecoveryCode::query()
        .filter(RecoveryCode::user_id.eq(user.id) & RecoveryCode::used_at.is_null())
        .count()
        .await
}

/// M62 : supprime le secret et les codes de secours.
pub async fn disable(user: &User) -> laravel::Result<()> {
    RecoveryCode::query()
        .filter(RecoveryCode::user_id.eq(user.id))
        .delete()
        .await?;
    TwoFactorSecret::query()
        .filter(TwoFactorSecret::user_id.eq(user.id))
        .delete()
        .await?;
    Ok(())
}

/// Lie le cookie au secret actuel : désactiver puis réactiver la 2FA retire la confiance.
fn fingerprint(user_id: u64, secret: &TwoFactorSecret) -> String {
    let digest = Sha256::digest(format!("{user_id}.{}", secret.secret_encrypted.as_str()).as_bytes());
    hex::encode(digest)[..32].to_owned()
}

/// La valeur du cookie d'appareil de confiance : « id.expiration.empreinte ».
pub fn trusted_value(user_id: u64, secret: &TwoFactorSecret) -> String {
    let expires = laravel::now().timestamp().as_second() + TRUSTED_DAYS * 86_400;
    format!("{user_id}.{expires}.{}", fingerprint(user_id, secret))
}

/// Le cookie envoyé par le navigateur fait-il confiance à cet appareil pour ce compte ?
pub fn is_trusted(value: Option<&str>, user_id: u64, secret: &TwoFactorSecret) -> bool {
    let Some(value) = value else {
        return false;
    };
    let mut parts = value.splitn(3, '.');
    let (Some(id), Some(expires), Some(print)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    id.parse::<u64>().is_ok_and(|id| id == user_id)
        && expires
            .parse::<i64>()
            .is_ok_and(|expires| expires > laravel::now().timestamp().as_second())
        && print == fingerprint(user_id, secret)
}

/// Les méthodes du sélecteur de S06 et M61 (D-118) : le code par e-mail et par SMS arrivent plus
/// tard (D-043, D-106), seule l'application d'authentification fonctionne.
pub fn methods() -> Vec<crate::modules::auth::contracts::TwoFactorMethod> {
    [
        ("app", "auth.two_factor.method_app", "smartphone", false),
        ("email", "auth.two_factor.method_email", "mail", true),
        ("sms", "auth.two_factor.method_sms", "message-square", true),
    ]
    .into_iter()
    .map(
        |(value, label, icon, soon)| crate::modules::auth::contracts::TwoFactorMethod {
            value: value.to_owned(),
            label: label.to_owned(),
            icon: icon.to_owned(),
            soon,
        },
    )
    .collect()
}
