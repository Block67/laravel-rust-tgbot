use app::modules::whales::ScanBlock;
use app::modules::whales::ScannedBlock;
use laravel::http::client;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_first_run_only_scans_the_latest_block(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("mempool.space/api/blocks/tip/height", "900010");
    let queue = queue::fake();

    app::modules::whales::check_new_blocks().await?;

    queue.assert_pushed_times::<ScanBlock>(1);
    queue.assert_pushed_where::<ScanBlock>(|job| job.height == 900_010);
    app.assert_database_has("scanned_blocks", json!({ "height": 900_010 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn new_blocks_since_the_last_scan_are_queued_once(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("mempool.space/api/blocks/tip/height", "900012");
    let queue = queue::fake();
    ScannedBlock::create().height(900_010).await?;

    app::modules::whales::check_new_blocks().await?;
    app::modules::whales::check_new_blocks().await?;

    queue.assert_pushed_times::<ScanBlock>(2);
    queue.assert_pushed_where::<ScanBlock>(|job| job.height == 900_011);
    queue.assert_pushed_where::<ScanBlock>(|job| job.height == 900_012);

    Ok(())
}

#[laravel::test]
async fn a_long_outage_only_catches_up_on_recent_blocks(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("mempool.space/api/blocks/tip/height", "900100");
    let queue = queue::fake();
    ScannedBlock::create().height(900_000).await?;

    app::modules::whales::check_new_blocks().await?;

    queue.assert_pushed_times::<ScanBlock>(3);
    queue.assert_not_pushed_where::<ScanBlock>(|job| job.height < 900_098);

    Ok(())
}
