use laravel::prelude::*;
use serde_json::json;

use crate::modules::{telegram, whales};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    telegram::api_routes(route);
    whales::api_routes(route);

    route.fallback(async || laravel::abort(404));
}
