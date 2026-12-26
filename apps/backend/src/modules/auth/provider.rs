use std::sync::Arc;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::authz::RoleAuthorizer;
use super::routes;
use crate::modules::core::authz::Authorizer;
use crate::modules::core::routing;

laravel::db::migrations!(fn migrations = "src/modules/auth/database/migrations");

pub struct AuthServiceProvider;

impl ServiceProvider for AuthServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.singleton_as(async |_| Ok(Arc::new(RoleAuthorizer) as Arc<dyn Authorizer>));
        routing::modules(app, routes::site, routes::app, routes::api);
    }
}
