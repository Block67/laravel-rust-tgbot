//! Fraud checks and reports: anyone can check an address, a site or a number,
//! and report a scam that a moderator then publishes.

pub mod bot;
pub mod checks;
mod config;
pub mod handlers;
mod report;

use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

pub use config::Checks;
pub use report::{Category, Report, ReportFactory, ReportPolicy, ReportStatus, Target};

pub fn web_routes(route: &mut Router) {
    route.get("/", handlers::home::show);

    route
        .get("/check", handlers::checks::show)
        .middleware(Throttle::per_minute(20).bucket("checks"));

    route.get("/reports/create", handlers::reports::create);
    route
        .post("/reports", handlers::reports::store)
        .middleware(Throttle::per_hour(10).bucket("reports"));

    route.prefix("/admin").middleware(Authenticate).group(|route| {
        route.get("/reports", handlers::moderation::index);
        route.put("/reports/{report}", handlers::moderation::update);
    });
}
