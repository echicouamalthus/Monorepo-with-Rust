use laravel::prelude::*;

// Les routes d'API vivent dans les modules (`src/modules/*/routes/api.rs`) ; ne reste ici que le 404.
pub fn routes(route: &mut Router) {
    route.fallback(async || laravel::abort(404));
}
