use app::modules::whales::{NotifyWhale, SendAlert};
use app::modules::whales::{Subscriber, WhaleTransaction};
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

const BTC: i64 = 100_000_000;

#[laravel::test]
async fn alerts_go_to_the_channel_and_matching_subscribers(app: Application) -> laravel::Result<()> {
    let queue = queue::fake().only::<SendAlert>();
    let whale = create!(WhaleTransaction::factory() { amount_sats: 300 * BTC }).await?;

    let interested = Subscriber::factory().min_btc(100).create().await?;
    Subscriber::factory().min_btc(500).create().await?;
    Subscriber::factory().min_btc(100).inactive().create().await?;

    app.job(NotifyWhale { whale }).await.assert_succeeded();

    queue.assert_pushed_times::<SendAlert>(2);
    queue.assert_pushed_where::<SendAlert>(|job| job.chat_id == "@baleines_test");
    queue.assert_pushed_where::<SendAlert>(|job| {
        job.chat_id == interested.chat_id.to_string() && job.text.contains("300,00 BTC")
    });

    Ok(())
}

#[laravel::test]
async fn small_whales_skip_the_channel(app: Application) -> laravel::Result<()> {
    let queue = queue::fake().only::<SendAlert>();
    let whale = create!(WhaleTransaction::factory() { amount_sats: 60 * BTC }).await?;
    Subscriber::factory().min_btc(50).create().await?;

    app.job(NotifyWhale { whale }).await.assert_succeeded();

    queue.assert_pushed_times::<SendAlert>(1);
    queue.assert_not_pushed_where::<SendAlert>(|job| job.chat_id == "@baleines_test");

    Ok(())
}
