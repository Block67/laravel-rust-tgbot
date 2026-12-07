use app::modules::whales::WhaleTransaction;
use app::modules::whales::{NotifyWhale, ScanBlock};
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

const BTC: i64 = 100_000_000;

fn fake_block() -> client::HttpFake {
    client::fake()
        .with("mempool.space/api/block-height/900000", "00000000blockhash")
        .with("mempool.space/api/v1/prices", json!({ "USD": 50_000, "EUR": 46_000 }))
        .with(
            "blockchain.info/rawblock/00000000blockhash",
            json!({
                "tx": [
                    {
                        "hash": "coinbase",
                        "inputs": [{ "sequence": 1 }],
                        "out": [{ "addr": "miner", "value": 3 * BTC }],
                    },
                    {
                        "hash": "whale",
                        "inputs": [{ "prev_out": { "addr": "cold", "value": 151 * BTC } }],
                        "out": [{ "addr": "exchange", "value": 150 * BTC }],
                    },
                    {
                        "hash": "big-change",
                        "inputs": [{ "prev_out": { "addr": "treasury", "value": 900 * BTC } }],
                        "out": [
                            { "addr": "shop", "value": 10 * BTC },
                            { "addr": "treasury", "value": 889 * BTC },
                        ],
                    },
                    {
                        "hash": "shrimp",
                        "inputs": [{ "prev_out": { "addr": "alice", "value": BTC } }],
                        "out": [{ "addr": "bob", "value": BTC / 2 }],
                    },
                ],
            }),
        )
        .prevent_stray_requests()
}

#[laravel::test]
async fn whale_transfers_in_a_block_are_recorded_and_announced(app: Application) -> laravel::Result<()> {
    let _http = fake_block();
    let queue = queue::fake().only::<NotifyWhale>();

    app.job(ScanBlock { height: 900_000 }).await.assert_succeeded();

    app.assert_database_count("whale_transactions", 1).await;
    app.assert_database_has(
        "whale_transactions",
        json!({ "txid": "whale", "block_height": 900_000, "amount_sats": 150 * BTC, "amount_usd": 7_500_000 }),
    )
    .await;
    queue.assert_pushed_times::<NotifyWhale>(1);
    queue.assert_pushed_where::<NotifyWhale>(|job| job.whale.txid == "whale");

    Ok(())
}

#[laravel::test]
async fn known_whales_are_not_announced_twice(app: Application) -> laravel::Result<()> {
    let _http = fake_block();
    let queue = queue::fake().only::<NotifyWhale>();
    create!(WhaleTransaction::factory() { txid: "whale" }).await?;

    app.job(ScanBlock { height: 900_000 }).await.assert_succeeded();

    app.assert_database_count("whale_transactions", 1).await;
    queue.assert_nothing_pushed();

    Ok(())
}
