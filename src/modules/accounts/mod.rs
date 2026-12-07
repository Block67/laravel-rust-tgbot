//! User accounts: moderators log in with e-mail and password.

mod admin_create;
mod sessions;
mod user;

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

pub use user::{User, UserFactory};

pub fn web_routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.post("/logout", sessions::destroy).middleware(Authenticate);
}
