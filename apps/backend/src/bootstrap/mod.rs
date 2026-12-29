//! Racine de composition : la seule partie qui connaît tous les modules.
//! Chaque sous-dossier a un seul rôle ; le métier reste dans `crate::modules`.

pub mod config;
mod console;
pub mod contracts;
mod mail;
pub mod middleware;
mod routes;
pub mod seeders;
pub mod testing;

use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use self::mail::{MAILER, MailpitConfig, MailpitTransport};
use self::middleware::{HandleInertiaRequests, require_two_factor};
use crate::modules;
use crate::modules::auth::User;
use crate::modules::auth::access::require_password_change;
use crate::modules::core::authz::CapabilityCatalog;
use crate::modules::core::errors;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        // Chaque module branche ses routes et ses migrations dans son provider.
        .with_providers(modules::register)
        .with_config(|config, env| {
            config.set(MailpitConfig {
                url: env
                    .get("MAILPIT_URL")
                    .unwrap_or_else(|| "http://127.0.0.1:8026".to_owned()),
            });
            config.mail.add_mailer(MAILER, MailerConfig::custom(MAILER));
        })
        .with_services(|app| {
            app.instance(CapabilityCatalog::new(modules::capability_specs()));
            app.mail().extend(MAILER, async |app, _mailer| {
                let url = app.config().section::<MailpitConfig>().url.clone();
                Ok(MailpitTransport { url })
            });
        })
        // Sous `/api`, toute erreur devient `{error: {key, code, fields}}` (02 §5.9, D-069).
        .with_errors(|handler, _| {
            handler.respond(errors::respond);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
                // Mot de passe temporaire : toute page renvoie vers S07 (D-114).
                web.append(require_password_change);
                // 2FA exigée par un rôle et pas encore activée : toute page renvoie vers S06 (D-117).
                web.append(require_two_factor);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
