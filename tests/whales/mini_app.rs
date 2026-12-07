use app::modules::whales::{Subscriber, WhaleTransaction};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::telegram_support::signed_init_data;

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

#[laravel::test]
async fn the_mini_app_lists_recent_whales(app: Application) -> laravel::Result<()> {
    create!(WhaleTransaction::factory() { amount_sats: 250 * 100_000_000_i64 }).await?;

    app.get("/app")
        .await
        .assert_inertia()
        .component("Whales/MiniApp")
        .has_count("whales", 1)
        .equals("whales.0.amount_btc", 250.0)
        .equals("count_today", 1)
        .equals("min_btc", 50);

    Ok(())
}

#[laravel::test]
async fn the_subscription_needs_valid_telegram_init_data(app: Application) {
    app.get("/api/mini-app/subscription").await.assert_unauthorized();

    let forged = signed_init_data(42, now()).replace("Ada", "Eve");
    app.get("/api/mini-app/subscription")
        .header("x-telegram-init-data", &forged)
        .await
        .assert_unauthorized();

    let expired = signed_init_data(42, now() - 2 * 24 * 60 * 60);
    app.get("/api/mini-app/subscription")
        .header("x-telegram-init-data", &expired)
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn a_telegram_user_sees_their_subscription(app: Application) -> laravel::Result<()> {
    Subscriber::factory().min_btc(500).create().chat_id(42).await?;

    app.get("/api/mini-app/subscription")
        .header("x-telegram-init-data", signed_init_data(42, now()))
        .await
        .assert_ok()
        .assert_json(json!({ "active": true, "min_btc": 500 }));

    Ok(())
}

#[laravel::test]
async fn a_telegram_user_can_change_their_alerts(app: Application) {
    app.put("/api/mini-app/subscription")
        .header("x-telegram-init-data", signed_init_data(42, now()))
        .json(json!({ "active": true, "min_btc": 1000 }))
        .await
        .assert_ok()
        .assert_json(json!({ "active": true, "min_btc": 1000 }));

    app.assert_database_has(
        "subscribers",
        json!({ "chat_id": 42, "min_btc": 1000, "username": "ada" }),
    )
    .await;
}

#[laravel::test]
async fn a_threshold_below_the_minimum_is_refused(app: Application) {
    app.put("/api/mini-app/subscription")
        .header("x-telegram-init-data", signed_init_data(42, now()))
        .json(json!({ "active": true, "min_btc": 10 }))
        .await
        .assert_unprocessable()
        .assert_json_path_where("errors.min_btc.0", |message: String| message.contains("50 BTC"));

    app.assert_database_count("subscribers", 0).await;
}
