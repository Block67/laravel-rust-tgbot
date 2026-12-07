use laravel::console::{Console, command};
use serde_json::json;

use crate::modules::telegram::api;

/// Point the Telegram bot at this application: webhook, commands and Mini App button.
#[command("telegram:setup")]
async fn telegram_setup(console: &mut Console) -> laravel::Result<()> {
    let config = api::config();
    if config.webhook_secret.is_empty() {
        console.error("Set TELEGRAM_WEBHOOK_SECRET in your .env first.");
        return Ok(());
    }

    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();

    let calls = [
        (
            "setWebhook",
            json!({
                "url": format!("{app_url}/api/telegram/webhook"),
                "secret_token": config.webhook_secret,
                "allowed_updates": ["message"],
            }),
        ),
        (
            "setMyCommands",
            json!({
                "commands": [
                    { "command": "verifier", "description": "Vérifier une adresse, un site ou un numéro" },
                    { "command": "signaler", "description": "Signaler une arnaque" },
                    { "command": "start", "description": "Recevoir les alertes baleines" },
                    { "command": "seuil", "description": "Choisir le montant minimum (en BTC)" },
                    { "command": "dernieres", "description": "Voir les dernières baleines" },
                    { "command": "stop", "description": "Arrêter les alertes" },
                ],
            }),
        ),
        (
            "setChatMenuButton",
            json!({
                "menu_button": {
                    "type": "web_app",
                    "text": "Baleines",
                    "web_app": { "url": format!("{app_url}/app") },
                },
            }),
        ),
    ];

    for (method, payload) in calls {
        let response = api::call(method, payload).await?;

        if response.successful() {
            console.success(format!("{method} ✓"));
        } else {
            console.error(format!("{method} failed: {}", response.text()));
        }
    }

    Ok(())
}
