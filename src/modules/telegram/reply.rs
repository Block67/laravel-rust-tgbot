use serde_json::{Value, json};

/// A message the bot sends back in the webhook response itself.
pub struct Reply {
    text: String,
    keyboard: Option<Value>,
}

impl Reply {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            keyboard: None,
        }
    }

    /// A button that opens a page of the app inside Telegram, as a Mini App.
    pub fn with_web_app(mut self, label: &str, url: String) -> Self {
        self.keyboard = Some(json!([[{ "text": label, "web_app": { "url": url } }]]));
        self
    }

    /// One button per row, each opening a link.
    pub fn with_links(mut self, links: &[(&str, String)]) -> Self {
        let rows = links
            .iter()
            .map(|(label, url)| json!([{ "text": label, "url": url }]))
            .collect();
        self.keyboard = Some(Value::Array(rows));
        self
    }

    pub fn into_webhook_answer(self, chat_id: i64) -> Value {
        let mut answer = json!({
            "method": "sendMessage",
            "chat_id": chat_id,
            "text": self.text,
            "parse_mode": "HTML",
            "link_preview_options": { "is_disabled": true },
        });

        if let Some(keyboard) = self.keyboard {
            answer["reply_markup"] = json!({ "inline_keyboard": keyboard });
        }

        answer
    }
}
