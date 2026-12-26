//! Les e-mails du module, construits sur le modèle commun de `auth::mail`.

use laravel::time::Timestamp;

use crate::modules::auth::User;
pub use crate::modules::auth::mail::{Notice, NoticeButton};
use crate::modules::auth::mail::{Writer, date};

/// S25 : le lien d'acceptation (S05), valable jusqu'à `expires_at`.
pub fn invitation(user: &User, inviter: &str, roles: &[String], url: String, expires_at: Timestamp) -> Notice {
    let w = Writer::for_user(user);
    let mut notice = w.notice(
        "invitation",
        w.text("users.mail.invitation_subject", &[("inviter", inviter)]),
        w.text("users.mail.invitation_title", &[]),
    );
    let body = if roles.is_empty() {
        w.text("users.mail.invitation_body", &[("inviter", inviter)])
    } else {
        w.text(
            "users.mail.invitation_body_roles",
            &[("inviter", inviter), ("roles", &roles.join(", "))],
        )
    };
    notice.paragraphs = vec![w.text("users.mail.hello", &[]), body];
    notice.button = Some(NoticeButton {
        label: w.text("users.mail.invitation_button", &[]),
        url,
    });
    notice.note = Some(w.text("users.mail.invitation_note", &[("date", &date(user, expires_at))]));
    notice.footer = w.text("users.mail.invitation_footer", &[]);
    notice
}

/// M23 « Envoyer un lien » : la page S04, valable `minutes` minutes et une seule fois.
pub fn password_reset(user: &User, url: String, minutes: u64) -> Notice {
    let w = Writer::for_user(user);
    let mut notice = w.notice(
        "password_reset",
        w.text("users.mail.reset_subject", &[]),
        w.text("users.mail.reset_title", &[]),
    );
    notice.paragraphs = vec![
        w.text("users.mail.hello_name", &[("name", &user.first_name)]),
        w.text("users.mail.reset_body", &[]),
    ];
    notice.button = Some(NoticeButton {
        label: w.text("users.mail.reset_button", &[]),
        url,
    });
    notice.note = Some(w.text("users.mail.reset_note", &[("minutes", &minutes.to_string())]));
    notice.footer = w.text("users.mail.reset_footer", &[]);
    notice
}

/// M21 « Prévenir par email » : la fin prévue et le motif, dans la langue du destinataire.
pub fn suspension(user: &User, ends_at: Option<Timestamp>, reason_fr: &str, reason_en: &str) -> Notice {
    let w = Writer::for_user(user);
    let mut notice = w.notice(
        "suspension",
        w.text("users.mail.suspension_subject", &[]),
        w.text("users.mail.suspension_title", &[]),
    );
    let until = match ends_at {
        Some(ends_at) => w.text("users.mail.suspension_until", &[("date", &date(user, ends_at))]),
        None => w.text("users.mail.suspension_manual", &[]),
    };
    let reason = if w.locale == "en" { reason_en } else { reason_fr };
    notice.paragraphs = vec![
        w.text("users.mail.hello_name", &[("name", &user.first_name)]),
        until,
        w.text("users.mail.suspension_reason", &[("reason", reason)]),
    ];
    notice.note = Some(w.text("users.mail.suspension_note", &[]));
    notice.footer = w.text("users.mail.suspension_footer", &[]);
    notice
}
