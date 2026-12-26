use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::routes;
use crate::modules::core::routing;

laravel::db::migrations!(fn migrations = "src/modules/settings/database/migrations");

pub struct SettingsServiceProvider;

impl ServiceProvider for SettingsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        routing::modules(app, routes::site, routes::app, routes::api);
    }
}
