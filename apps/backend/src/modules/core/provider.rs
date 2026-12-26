use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::{routes, routing};

laravel::db::migrations!(fn migrations = "src/modules/core/database/migrations");

pub struct CoreServiceProvider;

impl ServiceProvider for CoreServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        routing::modules(app, routes::site, routes::app, routes::api);
    }
}
