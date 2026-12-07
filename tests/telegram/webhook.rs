use app::modules::fraud::{Report, Target};
use app::modules::whales::{Subscriber, WhaleTransaction};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::telegram_support::WEBHOOK_SECRET;

fn message(chat_id: i64, text: &str) -> serde_json::Value {
    json!({
        "update_id": 1,
        "message": {
            "message_id": 7,
            "chat": { "id": chat_id, "type": "private" },
            "from": { "id": chat_id, "first_name": "Ada", "username": "ada" },
            "text": text,
        },
    })
}

#[laravel::test]
async fn calls_without_the_webhook_secret_are_rejected(app: Application) {
    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", "wrong")
        .json(message(42, "/start"))
        .await
        .assert_unauthorized();

    app.assert_database_count("subscribers", 0).await;
}

#[laravel::test]
async fn start_subscribes_and_offers_the_mini_app(app: Application) {
    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(message(42, "/start"))
        .await
        .assert_ok()
        .assert_json_path("method", "sendMessage")
        .assert_json_path("chat_id", 42)
        .assert_json_path_where("reply_markup.inline_keyboard.0.0.web_app.url", |url: String| {
            url.ends_with("/app")
        });

    app.assert_database_has(
        "subscribers",
        json!({ "chat_id": 42, "active": true, "min_btc": 100, "username": "ada" }),
    )
    .await;
}

#[laravel::test]
async fn start_reactivates_a_stopped_subscriber(app: Application) -> laravel::Result<()> {
    Subscriber::factory().inactive().create().chat_id(42).await?;

    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(message(42, "/start"))
        .await
        .assert_ok();

    app.assert_database_count("subscribers", 1).await;
    app.assert_database_has("subscribers", json!({ "chat_id": 42, "active": true }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_threshold_can_be_changed(app: Application) -> laravel::Result<()> {
    Subscriber::factory().create().chat_id(42).await?;

    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(message(42, "/seuil 500"))
        .await
        .assert_ok()
        .assert_json_path_where("text", |text: String| text.contains("500 BTC"));

    app.assert_database_has("subscribers", json!({ "chat_id": 42, "min_btc": 500 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_threshold_below_the_minimum_is_refused(app: Application) -> laravel::Result<()> {
    Subscriber::factory().create().chat_id(42).await?;

    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(message(42, "/seuil 3"))
        .await
        .assert_ok()
        .assert_json_path_where("text", |text: String| text.contains("Choisis un seuil entre 50"));

    app.assert_database_has("subscribers", json!({ "chat_id": 42, "min_btc": 100 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn stop_pauses_the_alerts(app: Application) -> laravel::Result<()> {
    Subscriber::factory().create().chat_id(42).await?;

    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(message(42, "/stop"))
        .await
        .assert_ok();

    app.assert_database_has("subscribers", json!({ "chat_id": 42, "active": false }))
        .await;

    Ok(())
}

#[laravel::test]
async fn latest_lists_the_most_recent_whales(app: Application) -> laravel::Result<()> {
    create!(WhaleTransaction::factory() { block_height: 900_001, amount_sats: 1_234 * 100_000_000_i64 }).await?;

    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(message(42, "/dernieres"))
        .await
        .assert_ok()
        .assert_json_path_where("text", |text: String| {
            text.contains("1\u{202f}234,00 BTC") && text.contains("900\u{202f}001")
        });

    Ok(())
}

#[laravel::test]
async fn group_messages_are_ignored(app: Application) {
    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(json!({ "update_id": 2, "message": { "chat": { "id": -100, "type": "group" }, "text": "/start" } }))
        .await
        .assert_ok()
        .assert_json(json!({}));

    app.assert_database_count("subscribers", 0).await;
}

#[laravel::test]
async fn verify_answers_with_the_risk_and_links(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "mempool.space/api/address/*",
            json!({ "chain_stats": { "funded_txo_sum": 0, "spent_txo_sum": 0, "tx_count": 0 } }),
        )
        .prevent_stray_requests();
    Report::factory()
        .approved()
        .about(Target::Bitcoin, "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa")
        .create()
        .await?;

    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(message(42, "/verifier 1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"))
        .await
        .assert_ok()
        .assert_json_path_where("text", |text: String| {
            text.contains("🟠 <b>Risque élevé</b>") && text.contains("Signalé")
        })
        .assert_json_path_where("reply_markup.inline_keyboard.0.0.url", |url: String| {
            url.ends_with("/check?q=1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa")
        });

    Ok(())
}

#[laravel::test]
async fn sending_a_bare_value_checks_it(app: Application) {
    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(message(42, "arnaque@gmail.com"))
        .await
        .assert_ok()
        .assert_json_path_where("text", |text: String| text.contains("<code>arnaque@gmail.com</code>"));
}

#[laravel::test]
async fn report_links_to_the_prefilled_form(app: Application) {
    app.post("/api/telegram/webhook")
        .header("x-telegram-bot-api-secret-token", WEBHOOK_SECRET)
        .json(message(42, "/signaler @faux_support"))
        .await
        .assert_ok()
        .assert_json_path_where("reply_markup.inline_keyboard.0.0.url", |url: String| {
            url.ends_with("/reports/create?q=%40faux_support")
        });
}
