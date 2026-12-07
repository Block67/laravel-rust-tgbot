//! The Telegram bot: Bot API calls, the webhook that routes commands to each module, and its setup.

pub mod api;
mod config;
mod reply;
mod setup;
pub mod webhook;

use laravel::prelude::*;

pub use api::TelegramUser;
pub use config::Telegram;
pub use reply::Reply;

pub fn api_routes(route: &mut Router) {
    route.post("/telegram/webhook", webhook::store);
}

/// An absolute URL to a page of this application, for message buttons.
pub fn app_url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url.trim_end_matches('/'))
}

/// Escapes text placed inside an HTML-formatted message.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
