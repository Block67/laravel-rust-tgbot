use std::collections::BTreeMap;

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client::{self, Response};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::Value;
use sha2::Sha256;

use crate::modules::telegram::Telegram;

type HmacSha256 = Hmac<Sha256>;

const INIT_DATA_HEADER: &str = "x-telegram-init-data";
const INIT_DATA_MAX_AGE_SECONDS: i64 = 24 * 60 * 60;

#[derive(Debug, Clone, Deserialize)]
pub struct TelegramUser {
    pub id: i64,
    pub first_name: Option<String>,
    pub username: Option<String>,
}

pub fn config() -> Telegram {
    laravel::config().section::<Telegram>().clone()
}

pub async fn call(method: &str, payload: Value) -> laravel::Result<Response> {
    let token = config().bot_token;
    if token.is_empty() {
        return Err(laravel::Error::msg("TELEGRAM_BOT_TOKEN is not set"));
    }

    // The token is part of the path, so the URL is never put in an error message...
    client::post(format!("https://api.telegram.org/bot{token}/{method}"))
        .json(payload)
        .await
        .map_err(|_| laravel::Error::msg(format!("the Telegram `{method}` request could not be sent")))
}

pub fn is_valid_webhook_secret(request: &Request) -> bool {
    let expected = config().webhook_secret;
    let given = request.header("x-telegram-bot-api-secret-token").unwrap_or_default();

    !expected.is_empty() && constant_time_eq(expected.as_bytes(), given.as_bytes())
}

pub fn mini_app_user(request: &Request) -> laravel::Result<TelegramUser> {
    let init_data = request.header(INIT_DATA_HEADER).or_abort(401)?;
    let now = laravel::now().timestamp().as_second();

    verify_init_data(init_data, &config().bot_token, now).or_abort(401)
}

pub fn verify_init_data(init_data: &str, bot_token: &str, now: i64) -> Option<TelegramUser> {
    if bot_token.is_empty() {
        return None;
    }

    let mut fields: BTreeMap<String, String> = form_urlencoded::parse(init_data.as_bytes()).into_owned().collect();
    let hash = hex::decode(fields.remove("hash")?).ok()?;

    let data_check_string = fields
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("\n");

    let mut secret = HmacSha256::new_from_slice(b"WebAppData").ok()?;
    secret.update(bot_token.as_bytes());

    let mut signature = HmacSha256::new_from_slice(&secret.finalize().into_bytes()).ok()?;
    signature.update(data_check_string.as_bytes());
    signature.verify_slice(&hash).ok()?;

    let auth_date: i64 = fields.get("auth_date")?.parse().ok()?;
    if now - auth_date > INIT_DATA_MAX_AGE_SECONDS {
        return None;
    }

    serde_json::from_str(fields.get("user")?).ok()
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |diff, (x, y)| diff | (x ^ y)) == 0
}
