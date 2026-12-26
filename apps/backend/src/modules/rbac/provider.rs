use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::routes;
use crate::modules::core::routing;

laravel::db::migrations!(fn migrations = "src/modules/rbac/database/migrations");

/// Les rôles et leurs droits sont dans `auth` (05 §2) ; `rbac` n'a que les demandes d'accès.
pub struct RbacServiceProvider;

impl ServiceProvider for RbacServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        routing::modules(app, routes::site, routes::app, routes::api);
    }
}
