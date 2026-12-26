use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

// Les pages vivent dans les modules (`src/modules/*/routes/{site,app}.rs`) ; ne reste ici que le 404.
pub fn routes(route: &mut Router) {
    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
