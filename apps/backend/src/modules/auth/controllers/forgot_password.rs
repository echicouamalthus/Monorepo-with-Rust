//! S03 « Mot de passe oublié » : un lien vers S04 par e-mail. La page répond la même chose
//! que l'adresse corresponde à un compte ou non (SEC-08).

use laravel::auth::Passwords;
use laravel::inertia::Page;
use laravel::mail;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::modules::auth::contracts::{ForgotPasswordProps, ForgotSent};
use crate::modules::auth::mail::{RESET_LINK_MINUTES, forgotten_password, reset_url};
use crate::modules::auth::validators::ForgotPassword;
use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::core::contracts;

/// Le flash qui fait passer la page à l'état « Lien envoyé ».
const SENT_KEY: &str = "forgot_sent";

/// « n…@mzgroupe.ci » : assez pour reconnaître son adresse, pas pour la lire par-dessus l'épaule.
pub fn masked(email: &str) -> String {
    match email.split_once('@') {
        Some((local, domain)) => {
            let first: String = local.chars().take(1).collect();
            format!("{first}…@{domain}")
        }
        None => "…".to_owned(),
    }
}

/// `GET /forgot-password`
pub async fn show(session: Session) -> Page {
    let sent = session.get::<String>(SENT_KEY).map(|email| ForgotSent {
        masked: masked(&email),
        email,
    });
    contracts::render(ForgotPasswordProps { sent })
}

/// `POST /forgot-password` : 5 demandes par minute au plus, par adresse et par IP (D-059).
/// Seul un compte actif reçoit le lien ; un second lien dans la minute n'est pas envoyé.
pub async fn store(passwords: Passwords<User>, form: ValidRequest<ForgotPassword>) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let email = input.email.trim().to_lowercase();
    let limit = Limit::per_minute(5);
    let key = format!("forgot:{email}|{}", request.ip());
    if rate_limit::attempt(&key, limit).await?.is_err() {
        invalid!(email => "auth.login.locked");
    }

    if let Some(user) = User::first_where(User::email.eq(&email)).await?
        && user.status == UserStatus::Active
        && user.password.is_some()
    {
        passwords
            .send_reset_link_with(&email, async |account, token| {
                let url = reset_url(&token, &email);
                mail::to(&account)
                    .queue(forgotten_password(&account, url, RESET_LINK_MINUTES))
                    .await
            })
            .await?;
        Origin::from_request(&request, None)
            .entry("user.password_reset_requested")
            .target("user", user.id)
            .record()
            .await?;
    }

    Ok(Redirect::to("/forgot-password").with(SENT_KEY, email))
}
