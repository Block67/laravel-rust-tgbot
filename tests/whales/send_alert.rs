use app::modules::whales::SendAlert;
use app::modules::whales::Subscriber;
use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn messages_are_sent_through_the_bot_api(app: Application) {
    let http = client::fake().with("api.telegram.org/*", json!({ "ok": true }));

    app.job(SendAlert {
        chat_id: "42".into(),
        text: "🐋 Baleine".into(),
    })
    .await
    .assert_succeeded();

    http.assert_sent(|request| {
        request.url() == "https://api.telegram.org/bot123456:test-token/sendMessage"
            && request.data()["chat_id"] == "42"
            && request.data()["parse_mode"] == "HTML"
    });
}

#[laravel::test]
async fn subscribers_who_blocked_the_bot_are_deactivated(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "api.telegram.org/*",
        client::response().status(403).json(json!({ "ok": false })),
    );
    let subscriber = Subscriber::factory().create().await?;

    app.job(SendAlert {
        chat_id: subscriber.chat_id.to_string(),
        text: "🐋".into(),
    })
    .await
    .assert_succeeded();

    assert!(!Subscriber::find_or_fail(subscriber.id).await?.active);

    Ok(())
}

#[laravel::test]
async fn rate_limited_messages_are_retried_later(app: Application) {
    let _http = client::fake().with(
        "api.telegram.org/*",
        client::response()
            .status(429)
            .json(json!({ "ok": false, "parameters": { "retry_after": 7 } })),
    );

    app.job(SendAlert {
        chat_id: "42".into(),
        text: "🐋".into(),
    })
    .await
    .assert_released_after(7.seconds());
}
