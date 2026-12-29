use laravel::inertia::{self, IntoProps, Props};
use laravel::prelude::*;
use serde::Serialize;
use specta::Type;

use crate::modules;
use crate::modules::auth::authz::grants_for;
use crate::modules::auth::contracts::{IssuedPasswords, SharedUser, TwoFactorSetup};
use crate::modules::auth::transformers::user_transformer;
use crate::modules::auth::{Role, User};
use crate::modules::core::authz::GridAction;
use crate::modules::core::contracts::{DeniedScreen, LocaleOption, ShellNotification};
use crate::modules::core::controllers::preferences;
use crate::modules::core::mockup as core_mockup;
use crate::modules::core::navigation::{self, Navigation};
use crate::modules::core::routing::{ADMIN_PREFIX, APP_HOME};
use crate::modules::core::search::{self, SearchCatalog};
use crate::modules::core::settings;
use crate::modules::teams::queries::memberships;
use crate::modules::users::contracts::Impersonation;
use crate::modules::users::contracts::{ImportPreview, ImportResult};
use crate::modules::users::{self as users, IMPERSONATION_STARTED_KEY, IMPERSONATOR_SESSION_KEY};

pub struct HandleInertiaRequests;

/// Les props reçues par toutes les pages, en plus des leurs.
#[derive(Debug, Serialize, Type)]
pub struct SharedProps {
    /// Le nom de l'application (`APP_NAME`).
    pub name: String,
    pub user: Option<SharedUser>,
    /// Les capabilities de l'utilisateur ; un super-admin les a toutes.
    pub authz: Vec<String>,
    pub impersonation: Option<Impersonation>,
    pub flash: Flash,
    /// La barre latérale de l'utilisateur (D-096), vide pour un invité.
    pub navigation: Navigation,
    /// La recherche Ctrl K : raccourcis autorisés et onglets de la barre.
    /// (`palette` et non `search`, que des pages emploient déjà pour leur filtre.)
    pub palette: SearchCatalog,
    /// La cloche de la topbar ; données de la maquette pour l'espace d'administration (D-116).
    pub notifications: Vec<ShellNotification>,
    /// Ce que l'écran 403 dit de l'adresse demandée, quand un onglet ou la zone admin est refusé.
    pub denied: Option<DeniedScreen>,
    /// `dark` ou `light`, depuis le cookie `theme` (D-037).
    pub theme: String,
    /// `fr` ou `en`, depuis le cookie `locale` (D-035) ; la langue de vue-i18n et de `<html lang>`.
    pub locale: String,
    /// Les langues proposées par la bascule FR / EN.
    pub locales: Vec<LocaleOption>,
    /// `auth.password_min_length` (D-055) : les règles affichées sous les champs mot de passe.
    pub password_min_length: u32,
}

#[derive(Debug, Serialize, Type)]
pub struct Flash {
    /// Le message vert après une action (`Redirect::with("status", ..)`).
    pub status: Option<String>,
    /// La seconde ligne du toast vert, quand l'action en dit plus (E30 « 2 membres ont reçu… »).
    pub status_detail: Option<String>,
    /// Mots de passe temporaires, montrés une seule fois par E24 (D-114).
    pub passwords: Option<IssuedPasswords>,
    /// S26 à l'étape « Vérification », après lecture du fichier.
    pub import_preview: Option<ImportPreview>,
    /// E22 : le toast « Import terminé » et son rapport.
    pub import_result: Option<ImportResult>,
    /// M61 étape 1 : le QR code de l'activation commencée.
    pub two_factor_setup: Option<TwoFactorSetup>,
    /// M61 étape 3 et M62 « Régénérer » : les codes de secours, montrés une seule fois.
    pub recovery_codes: Option<Vec<String>>,
    /// E06 : la référence de la demande d'accès qui vient d'être envoyée (M06).
    pub access_request: Option<String>,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let status = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("status"));
        let status_detail = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("status_detail"));
        let passwords = request
            .session()
            .ok()
            .and_then(|session| session.get::<IssuedPasswords>("passwords"));
        let import_preview = request
            .session()
            .ok()
            .and_then(|session| session.get::<ImportPreview>("import_preview"));
        let import_result = request
            .session()
            .ok()
            .and_then(|session| session.get::<ImportResult>("import_result"));
        let two_factor_setup = request
            .session()
            .ok()
            .and_then(|session| session.get::<TwoFactorSetup>("two_factor_setup"));
        let recovery_codes = request
            .session()
            .ok()
            .and_then(|session| session.get::<Vec<String>>("recovery_codes"));
        let access_request = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>(modules::rbac::controllers::access_requests::SENT_FLASH));

        let (user, authz, role_labels) = match request.user::<User>().await? {
            Some(user) => {
                let grants = grants_for(&user).await?;
                let authz: Vec<String> = if grants.is_super {
                    modules::capabilities().into_iter().map(String::from).collect()
                } else {
                    grants.capabilities.clone()
                };
                // Le rôle super d'abord, puis l'ordre alphabétique : un seul libellé sous le nom.
                let mut roles: Vec<Role> = user.roles().get().await?;
                roles.sort_by(|a, b| b.is_super.cmp(&a.is_super).then_with(|| a.label.cmp(&b.label)));
                let labels: Vec<String> = roles.into_iter().map(|role| role.label).collect();
                let mut shared = user_transformer::to_shared(&user);
                shared.role = labels.first().cloned();
                shared.team = memberships::shown_names(&[user.id]).await?.remove(&user.id);
                (Some(shared), authz, labels)
            }
            None => (None, Vec::new(), Vec::new()),
        };

        // L'admin qui agit au nom de l'utilisateur connecté (bandeau « Revenir à mon compte »).
        let session = request.session().ok();
        let impersonator_id = session
            .as_ref()
            .and_then(|session| session.get::<u64>(IMPERSONATOR_SESSION_KEY));
        let impersonation = match impersonator_id {
            Some(id) => User::find(id).await?.map(|admin| Impersonation {
                impersonator: user_transformer::to_shared(&admin),
                started_at: session
                    .as_ref()
                    .and_then(|session| session.get::<String>(IMPERSONATION_STARTED_KEY)),
            }),
            None => None,
        };

        let allows = |capability: &str| authz.iter().any(|granted| granted == capability);
        let admin = allows("admin.access");
        let navigation = if user.is_some() {
            let home = if admin { ADMIN_PREFIX } else { APP_HOME };
            // Ni modules désactivables (RG-20) ni ordre de l'organisation (D-100) tant que le
            // module `settings` n'existe pas (phase 6) : tous actifs, dans l'ordre de la maquette.
            let order: Vec<String> = modules::DEFAULT_ORDER
                .iter()
                .map(|module| (*module).to_owned())
                .collect();
            navigation::build(home, &modules::navigation(), allows, |_| true, Some(&order))
        } else {
            Navigation::default()
        };

        let palette = if user.is_some() {
            SearchCatalog {
                entries: search::build(&navigation, &modules::search_shortcuts(), allows),
                people: users::search::PEOPLE_REQUIRES
                    .iter()
                    .all(|capability| allows(capability))
                    .then(|| users::search::PEOPLE_ROUTE.to_owned()),
            }
        } else {
            SearchCatalog::default()
        };
        let notifications = if admin {
            core_mockup::NOTIFICATIONS
                .iter()
                .map(|(icon, title, detail, unread)| ShellNotification {
                    icon: (*icon).to_owned(),
                    title: (*title).to_owned(),
                    detail: (*detail).to_owned(),
                    unread: *unread,
                })
                .collect()
        } else {
            Vec::new()
        };

        let denied = if user.is_some() {
            denied_screen(request.uri().path(), &allows, role_labels)
        } else {
            None
        };

        let shared = SharedProps {
            name: laravel::config().app.name.clone(),
            user,
            authz,
            impersonation,
            flash: Flash {
                status,
                status_detail,
                passwords,
                import_preview,
                import_result,
                two_factor_setup,
                recovery_codes,
                access_request,
            },
            navigation,
            palette,
            notifications,
            denied,
            theme: preferences::theme_of(request).await?.to_owned(),
            locale: preferences::locale_of(request).await?.to_owned(),
            locales: preferences::locale_options(),
            password_min_length: settings::current().await?.password_min_length,
        };
        shared.into_props().map_err(laravel::Error::from)
    }

    fn error_page(&self) -> Option<&str> {
        Some("core/error")
    }
}

/// Le libellé d'une colonne de la grille (S28), `None` pour un droit hors colonnes.
fn column_label(action: GridAction) -> Option<&'static str> {
    Some(match action {
        GridAction::View => "users.grid_column.view",
        GridAction::Create => "users.grid_column.create",
        GridAction::Update => "users.grid_column.update",
        GridAction::Delete => "users.grid_column.delete",
        GridAction::Export => "users.grid_column.export",
        GridAction::Approve => "users.grid_column.approve",
        GridAction::Other => return None,
    })
}

/// L'onglet refusé de la barre, ou toute la zone admin sans `admin.access` (E05).
fn denied_screen(path: &str, allows: &impl Fn(&str) -> bool, roles: Vec<String>) -> Option<DeniedScreen> {
    let items = modules::navigation();
    let (title, screen, missing) = match navigation::denied(path, &items, allows) {
        // « Utilisateurs › Inviter » : le module, puis l'onglet s'il a un autre nom.
        Some((item, tab, missing)) if tab.label != item.label => {
            (item.denied, format!("{}|{}", item.label, tab.label), missing)
        }
        Some((item, _, missing)) => (item.denied, item.label.to_owned(), missing),
        None if path.starts_with(ADMIN_PREFIX) && !allows("admin.access") => (
            "core.denied.admin",
            "core.denied.admin_screen".to_owned(),
            "admin.access",
        ),
        None => return None,
    };
    let spec = modules::capability_specs()
        .into_iter()
        .find(|spec| spec.name == missing)?;
    Some(DeniedScreen {
        title: title.to_owned(),
        resource: spec.resource.to_owned(),
        permission: column_label(spec.action).unwrap_or(spec.label).to_owned(),
        roles,
        capability: missing.to_owned(),
        path: path.to_owned(),
        screen,
    })
}
