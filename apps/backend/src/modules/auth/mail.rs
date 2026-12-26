//! Le modèle commun des e-mails (maquette « Socle · E-mails transactionnels ») :
//! `resources/views/mail/notice.html`, rempli dans la langue du destinataire.

use laravel::mail::{Mailable, Message};
use laravel::time::{Dates, Timestamp};
use laravel::view::view;
use serde::Serialize;

use crate::modules::auth::User;
use crate::modules::core::i18n::translate;

#[derive(Debug, Clone, Serialize)]
pub struct NoticeButton {
    pub label: String,
    pub url: String,
}

/// Un e-mail du modèle commun.
#[derive(Debug, Clone, Serialize)]
pub struct Notice {
    /// `invitation`, `password_reset`, `forgotten_password` ou `suspension`.
    pub kind: &'static str,
    pub subject: String,
    pub title: String,
    pub paragraphs: Vec<String>,
    pub button: Option<NoticeButton>,
    pub note: Option<String>,
    /// « Si le bouton ne fonctionne pas… », suivi du lien.
    pub fallback: String,
    pub footer: String,
    pub legal: String,
}

impl Mailable for Notice {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(self.subject.clone())
            .view(view("mail.notice", self)))
    }
}

/// La langue et le nom de l'application, communs à chaque texte.
pub struct Writer {
    pub locale: String,
    pub app: String,
}

impl Writer {
    pub fn for_user(user: &User) -> Self {
        Self {
            locale: user.locale.clone().unwrap_or_else(|| "fr".to_owned()),
            app: laravel::config().app.name.clone(),
        }
    }

    pub fn text(&self, key: &str, params: &[(&str, &str)]) -> String {
        let mut params = params.to_vec();
        params.push(("app", &self.app));
        translate(&self.locale, key, &params)
    }

    pub fn notice(&self, kind: &'static str, subject: String, title: String) -> Notice {
        Notice {
            kind,
            subject,
            title,
            paragraphs: Vec::new(),
            button: None,
            note: None,
            fallback: self.text("users.mail.fallback", &[]),
            footer: String::new(),
            legal: self.text("users.mail.legal", &[]),
        }
    }
}

/// « 1er janvier 2027 » / « January 1, 2027 », dans la langue et le fuseau du destinataire
/// (Abidjan par défaut), comme la maquette des e-mails.
pub fn date(user: &User, at: Timestamp) -> String {
    let zone = user.timezone.as_deref().unwrap_or("Africa/Abidjan");
    let parts = match at.in_tz(zone) {
        Ok(local) => local.format("%-d %m %Y").to_string(),
        Err(_) => at.format("%-d %m %Y").to_string(),
    };
    let mut parts = parts.split(' ');
    let (day, month, year) = (
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
    );
    let month = match month {
        "01" => "core.date.january",
        "02" => "core.date.february",
        "03" => "core.date.march",
        "04" => "core.date.april",
        "05" => "core.date.may",
        "06" => "core.date.june",
        "07" => "core.date.july",
        "08" => "core.date.august",
        "09" => "core.date.september",
        "10" => "core.date.october",
        "11" => "core.date.november",
        _ => "core.date.december",
    };
    let locale = user.locale.as_deref().unwrap_or("fr");
    let day = if day == "1" {
        translate(locale, "core.date.first_day", &[])
    } else {
        day.to_owned()
    };
    let month = translate(locale, month, &[]);
    translate(
        locale,
        "core.date.long",
        &[("day", &day), ("month", &month), ("year", year)],
    )
}

/// Durée d'un lien de réinitialisation, fixée par `Passwords` (60 minutes).
pub const RESET_LINK_MINUTES: u64 = 60;

/// Le lien de S04 : le jeton, et l'adresse dans la requête (`?email=…`) telle qu'elle a servi
/// à créer le jeton.
pub fn reset_url(token: &str, email: &str) -> String {
    let encoded: String = email
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect();
    laravel::url::to(&format!("/reset-password/{token}?email={encoded}"))
}

/// S03 « Mot de passe oublié » : la page S04, valable `minutes` minutes et une seule fois.
pub fn forgotten_password(user: &User, url: String, minutes: u64) -> Notice {
    let w = Writer::for_user(user);
    let mut notice = w.notice(
        "forgotten_password",
        w.text("users.mail.reset_subject", &[]),
        w.text("users.mail.reset_title", &[]),
    );
    notice.paragraphs = vec![
        w.text("users.mail.hello_name", &[("name", &user.first_name)]),
        w.text("auth.mail.forgot_body", &[]),
    ];
    notice.button = Some(NoticeButton {
        label: w.text("users.mail.reset_button", &[]),
        url,
    });
    notice.note = Some(w.text("users.mail.reset_note", &[("minutes", &minutes.to_string())]));
    notice.footer = w.text("auth.mail.forgot_footer", &[]);
    notice
}
