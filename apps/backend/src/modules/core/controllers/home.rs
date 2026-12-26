//! La vitrine (zone site) et les pages d'accueil provisoires des zones app et admin.

use laravel::container::Inject;
use laravel::inertia::Page;
use laravel::prelude::*;

use crate::modules::core::authz::Authorizer;
use crate::modules::core::contracts::{self, AdminHomeProps, HomeProps, HomeTask, SiteFeature, SiteHomeProps};
use crate::modules::core::mockup;
use crate::modules::core::routing;

/// `GET /` → `src/modules/core/ui/pages/site/home.vue` (S00). Visible sans connexion ;
/// un utilisateur connecté y trouve le lien vers son espace (D-097).
pub async fn site(authorizer: Inject<dyn Authorizer>, request: Request) -> laravel::Result<Page> {
    let space = routing::space(&*authorizer, &request).await?;

    Ok(contracts::render(SiteHomeProps {
        space: space.map(String::from),
        features: FEATURES
            .iter()
            .map(|(icon, title, text)| SiteFeature {
                icon: (*icon).to_owned(),
                title: (*title).to_owned(),
                text: (*text).to_owned(),
            })
            .collect(),
    }))
}

/// Les atouts de la vitrine (maquette S00) : icône, puis clés du titre et du texte (D-036).
const FEATURES: &[(&str, &str, &str)] = &[
    (
        "users",
        "core.site.features.accounts.title",
        "core.site.features.accounts.text",
    ),
    (
        "shield-check",
        "core.site.features.security.title",
        "core.site.features.security.text",
    ),
    (
        "scroll-text",
        "core.site.features.audit.title",
        "core.site.features.audit.text",
    ),
    (
        "layout-grid",
        "core.site.features.modules.title",
        "core.site.features.modules.text",
    ),
];

/// `GET /app` → `src/modules/core/ui/pages/home.vue` (S09).
#[laravel::auth::page(home)]
pub async fn app() -> Page {
    contracts::render(HomeProps {
        shortcuts: mockup::SHORTCUTS
            .iter()
            .map(|(icon, title, text)| SiteFeature {
                icon: (*icon).to_owned(),
                title: (*title).to_owned(),
                text: (*text).to_owned(),
            })
            .collect(),
        tasks: mockup::TASKS
            .iter()
            .map(|(title, due, tone)| HomeTask {
                title: (*title).to_owned(),
                due: (*due).to_owned(),
                tone: (*tone).to_owned(),
            })
            .collect(),
    })
}

/// `GET /admin` → `src/modules/core/ui/pages/admin/home.vue` (S10).
pub async fn admin() -> Page {
    contracts::render(AdminHomeProps {})
}
