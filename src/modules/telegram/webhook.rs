use laravel::config::Section;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::modules::fraud::{self, Checks};
use crate::modules::telegram::{Reply, api};
use crate::modules::whales::{self, Whales};

#[derive(Deserialize)]
struct Update {
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    chat: Chat,
    from: Option<Sender>,
    text: Option<String>,
}

#[derive(Deserialize)]
struct Chat {
    id: i64,
    #[serde(rename = "type")]
    kind: String,
}

/// The person who wrote to the bot.
#[derive(Clone, Default, Deserialize)]
pub struct Sender {
    pub first_name: Option<String>,
    pub username: Option<String>,
}

pub async fn store(
    whales_config: Section<Whales>,
    checks_config: Section<Checks>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    laravel::abort_unless(api::is_valid_webhook_secret(&request), 401)?;

    let body = request.content().or_abort(400)?;
    let update: Update = serde_json::from_slice(body).ok().or_abort(400)?;
    let Some(message) = update.message else {
        return Ok(Json(json!({})));
    };
    if message.chat.kind != "private" {
        return Ok(Json(json!({})));
    }

    let chat_id = message.chat.id;
    let text = message.text.as_deref().unwrap_or_default().trim();
    let (command, argument) = text.split_once(' ').unwrap_or((text, ""));
    let command = command.split('@').next().unwrap_or_default();
    let argument = argument.trim();

    let reply = match command {
        "/start" => whales::bot::start(chat_id, message.from.unwrap_or_default()).await?,
        "/seuil" => whales::bot::threshold(chat_id, argument, whales_config.min_btc).await?,
        "/stop" => whales::bot::stop(chat_id).await?,
        "/dernieres" => whales::bot::latest().await?,
        "/verifier" => fraud::bot::verify(argument, &checks_config).await?,
        "/signaler" => fraud::bot::report_link(argument, &checks_config),
        _ if fraud::bot::is_checkable(text, &checks_config) => fraud::bot::verify(text, &checks_config).await?,
        _ => help(),
    };

    Ok(Json(reply.into_webhook_answer(chat_id)))
}

fn help() -> Reply {
    Reply::text(
        "Commandes disponibles :\n\n\
         🛡 /verifier &lt;adresse, site ou numéro&gt; — vérifier avant de payer\n\
         🚩 /signaler — signaler une arnaque\n\n\
         🐋 /start — recevoir les alertes baleines\n\
         /seuil 500 — choisir le montant minimum (en BTC)\n\
         /dernieres — voir les dernières baleines\n\
         /stop — arrêter les alertes",
    )
    .with_web_app(whales::bot::APP_BUTTON, crate::modules::telegram::app_url("/app"))
}
