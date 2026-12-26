use std::sync::Arc;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::DatabaseAuditLog;
use super::routes;
use crate::modules::core::audit::AuditLog;
use crate::modules::core::routing;

laravel::db::migrations!(fn migrations = "src/modules/audit/database/migrations");

pub struct AuditServiceProvider;

impl ServiceProvider for AuditServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.singleton_as(async |_| Ok(Arc::new(DatabaseAuditLog) as Arc<dyn AuditLog>));
        routing::modules(app, routes::site, routes::app, routes::api);
    }
}
