use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::modules::accounts::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            user => user.map(|user| json!({ "name": user.name, "is_admin": user.is_admin })),
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
