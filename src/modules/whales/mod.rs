//! Bitcoin whale alerts: every new block is scanned for big transfers, which go to subscribers and a channel.

mod bitcoin;
pub mod bot;
mod config;
mod handlers;
pub mod jobs;
mod scan_command;
mod scanned_block;
mod subscriber;
mod whale_transaction;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

pub use config::Whales;
pub use jobs::{NotifyWhale, ScanBlock, SendAlert};
pub use scanned_block::ScannedBlock;
pub use subscriber::{Subscriber, SubscriberFactory};
pub use whale_transaction::{SATS_PER_BTC, WhaleTransaction, WhaleTransactionFactory, thousands};

const MAX_CATCH_UP_BLOCKS: i64 = 3;

pub fn web_routes(route: &mut Router) {
    route.get("/app", handlers::mini_app::show);
}

pub fn api_routes(route: &mut Router) {
    route.get("/mini-app/subscription", handlers::subscriptions::show);
    route.put("/mini-app/subscription", handlers::subscriptions::update);
}

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(check_new_blocks)
        .name("check-new-blocks")
        .every_minute()
        .without_overlapping();
}

pub async fn check_new_blocks() -> laravel::Result<()> {
    let tip = bitcoin::tip_height().await?;

    let last_scanned = ScannedBlock::query()
        .order_by(ScannedBlock::height.desc())
        .first()
        .await?
        .map(|block| block.height);

    let first = match last_scanned {
        Some(height) => (height + 1).max(tip - MAX_CATCH_UP_BLOCKS + 1),
        None => tip,
    };

    for height in first..=tip {
        ScannedBlock::create().height(height).await?;
        ScanBlock { height }.dispatch().await?;
    }

    Ok(())
}
