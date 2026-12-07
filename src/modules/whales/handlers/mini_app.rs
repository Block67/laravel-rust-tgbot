use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::modules::whales::Whales;
use crate::modules::whales::{SATS_PER_BTC, WhaleTransaction};

const RECENT_WHALES: u64 = 30;

#[derive(Serialize)]
struct WhaleRow {
    txid: String,
    block_height: i64,
    amount_btc: f64,
    amount_usd: i64,
    url: String,
    seen_at: String,
}

pub async fn show(whales: Section<Whales>) -> laravel::Result<Page> {
    let recent = WhaleTransaction::query()
        .order_by(WhaleTransaction::block_height.desc())
        .order_by(WhaleTransaction::amount_sats.desc())
        .limit(RECENT_WHALES)
        .get()
        .await?;

    let day_ago = laravel::now().timestamp() - std::time::Duration::from_secs(24 * 60 * 60);
    let today: Vec<&WhaleTransaction> = recent.iter().filter(|whale| whale.created_at >= day_ago).collect();
    let btc_today = today.iter().map(|whale| whale.amount_sats).sum::<i64>() / SATS_PER_BTC;

    let rows: Vec<WhaleRow> = recent
        .iter()
        .map(|whale| WhaleRow {
            txid: whale.txid.clone(),
            block_height: whale.block_height,
            amount_btc: whale.amount_btc(),
            amount_usd: whale.amount_usd,
            url: whale.explorer_url(),
            seen_at: whale.created_at.to_string(),
        })
        .collect();

    Ok(inertia::render(
        "Whales/MiniApp",
        props! {
            whales => rows,
            count_today => today.len(),
            btc_today => btc_today,
            min_btc => whales.min_btc,
        },
    ))
}
