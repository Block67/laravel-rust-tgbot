use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Attempt, Queueable, job};
use serde_json::json;

use crate::modules::telegram::api;
use crate::modules::whales::Subscriber;

#[derive(Queueable)]
pub struct SendAlert {
    pub chat_id: String,
    pub text: String,
}

#[job(retry_for = 1.hours(), max_errors = 3)]
impl SendAlert {
    async fn handle(self, attempt: &Attempt) -> laravel::Result<()> {
        let response = api::call(
            "sendMessage",
            json!({
                "chat_id": self.chat_id,
                "text": self.text,
                "parse_mode": "HTML",
                "link_preview_options": { "is_disabled": true },
            }),
        )
        .await?;

        match response.status().as_u16() {
            200 => Ok(()),
            403 => self.unsubscribe_blocked_chat().await,
            429 => {
                let retry_after = response.json::<serde_json::Value>()?["parameters"]["retry_after"]
                    .as_i64()
                    .unwrap_or(30);
                attempt.release(retry_after.seconds());
                Ok(())
            }
            status => Err(laravel::Error::msg(format!(
                "Telegram refused the message to `{}` with status {status}",
                self.chat_id
            ))),
        }
    }
}

impl SendAlert {
    async fn unsubscribe_blocked_chat(&self) -> laravel::Result<()> {
        let Ok(chat_id) = self.chat_id.parse::<i64>() else {
            return Ok(());
        };

        let blocked = Subscriber::query().filter(Subscriber::chat_id.eq(chat_id));
        update!(blocked { active: false }).await?;

        Ok(())
    }
}
