use std::sync::Arc;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::reader::Reader;
use super::routes;
use crate::modules::core::routing;
use crate::modules::core::settings::SettingsReader;

laravel::db::migrations!(fn migrations = "src/modules/settings/database/migrations");

pub struct SettingsServiceProvider;

impl ServiceProvider for SettingsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.singleton_as(async |_| Ok(Arc::new(Reader) as Arc<dyn SettingsReader>));
        routing::modules(app, routes::site, routes::app, routes::api);
    }
}
