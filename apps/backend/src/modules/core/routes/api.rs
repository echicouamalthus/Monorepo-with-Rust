use laravel::prelude::*;
use serde_json::json;

/// `GET /api/version` : sans jeton.
pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
}
