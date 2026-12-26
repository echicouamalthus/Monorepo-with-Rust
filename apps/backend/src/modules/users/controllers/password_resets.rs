//! M23 : réinitialiser le mot de passe d'un compte, par lien (S04) ou mot de passe temporaire
//! (E24, D-114), et au besoin sa double authentification (D-121).

use laravel::auth::Passwords;
use laravel::mail;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::auth::access::revoke_access;
use crate::modules::auth::contracts::IssuedPasswords;
use crate::modules::auth::mail::{RESET_LINK_MINUTES, reset_url};
use crate::modules::auth::two_factor;
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::users::actions::{reset_password, reset_two_factor};
use crate::modules::users::mail as notices;
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::validators::ResetUserPassword;

/// `POST /admin/users/{user}/password-reset`
pub async fn store(
    passwords: Passwords<User>,
    Authenticated(me): Authenticated<User>,
    mut user: User,
    form: ValidRequest<ResetUserPassword>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    // Refusée avant tout changement : rien n'est fait à moitié.
    let reset_mfa = input.reset_two_factor && {
        me.authorize(UserPolicy::reset_two_factor, &user).await?;
        two_factor::is_enabled(&user).await?
    };

    if input.method == "temporary" {
        let (issued, closed) = reset_password::temporary(&me, &mut user, input.sign_out, &origin).await?;
        if reset_mfa {
            reset_two_factor::handle(&mut user, false, &origin).await?;
        }
        let done = if reset_mfa {
            "users.password_reset.temporary_done_mfa"
        } else {
            "users.password_reset.temporary_done"
        };
        return Ok(Redirect::back()
            .with("status", message(done, &[("name", user.name.as_str())]))
            .with(
                "passwords",
                IssuedPasswords {
                    context: "reset".to_owned(),
                    items: vec![issued],
                    roles: Vec::new(),
                    signed_out: Some(closed),
                },
            ));
    }

    reset_password::check(&me, &user)?;
    let email = user.email.clone();
    // Un second lien dans la minute n'est pas envoyé : le premier reste le bon.
    passwords
        .send_reset_link_with(&email, async |account, token| {
            let url = reset_url(&token, &email);
            mail::to(&account)
                .queue(notices::password_reset(&account, url, RESET_LINK_MINUTES))
                .await
        })
        .await?;
    let closed = if input.sign_out {
        revoke_access(&mut user).await?
    } else {
        0
    };
    origin
        .entry("user.password_reset_sent")
        .target("user", user.id)
        .after(json!({ "method": "link", "closed": closed }))
        .record()
        .await?;
    if reset_mfa {
        reset_two_factor::handle(&mut user, false, &origin).await?;
    }

    let sent = if reset_mfa {
        "users.password_reset.link_sent_mfa"
    } else {
        "users.password_reset.link_sent"
    };
    Ok(Redirect::back().with("status", message(sent, &[("email", user.email.as_str())])))
}
