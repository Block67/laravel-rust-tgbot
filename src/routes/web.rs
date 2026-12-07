use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::modules::{accounts, fraud, whales};

pub fn routes(route: &mut Router) {
    fraud::web_routes(route);
    whales::web_routes(route);
    accounts::web_routes(route);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
