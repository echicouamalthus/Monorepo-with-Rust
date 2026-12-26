use std::sync::Arc;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::directory::Directory;
use super::routes;
use crate::modules::core::authz::TeamDirectory;
use crate::modules::core::routing;

laravel::db::migrations!(fn migrations = "src/modules/teams/database/migrations");

pub struct TeamsServiceProvider;

impl ServiceProvider for TeamsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.singleton_as(async |_| Ok(Arc::new(Directory) as Arc<dyn TeamDirectory>));
        routing::modules(app, routes::site, routes::app, routes::api);
    }
}
