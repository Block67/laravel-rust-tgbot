use std::collections::HashSet;

use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;

const MEMPOOL_API: &str = "https://mempool.space/api";
const BLOCKCHAIN_INFO: &str = "https://blockchain.info";

pub struct Transfer {
    pub txid: String,
    pub moved_sats: i64,
}

pub async fn tip_height() -> laravel::Result<i64> {
    let response = client::get(format!("{MEMPOOL_API}/blocks/tip/height"))
        .ensure_successful()
        .await?;

    response
        .text()
        .trim()
        .parse()
        .context("mempool.space returned an invalid tip height")
}

pub async fn block_hash(height: i64) -> laravel::Result<String> {
    let response = client::get(format!("{MEMPOOL_API}/block-height/{{height}}"))
        .url_parameters([("height", height.to_string())])
        .ensure_successful()
        .await?;

    Ok(response.text().trim().to_owned())
}

pub async fn usd_price() -> laravel::Result<i64> {
    #[derive(Deserialize)]
    struct Prices {
        #[serde(rename = "USD")]
        usd: i64,
    }

    let prices: Prices = client::get(format!("{MEMPOOL_API}/v1/prices"))
        .ensure_successful()
        .await?
        .json()?;

    Ok(prices.usd)
}

pub async fn block_transfers(hash: &str) -> laravel::Result<Vec<Transfer>> {
    let block: RawBlock = client::get(format!("{BLOCKCHAIN_INFO}/rawblock/{{hash}}"))
        .url_parameters([("hash", hash)])
        .timeout(3.minutes())
        .ensure_successful()
        .await?
        .json()?;

    Ok(block.tx.into_iter().filter_map(RawTransaction::into_transfer).collect())
}

#[derive(Deserialize)]
struct RawBlock {
    tx: Vec<RawTransaction>,
}

#[derive(Deserialize)]
struct RawTransaction {
    hash: String,
    inputs: Vec<RawInput>,
    out: Vec<RawOutput>,
}

#[derive(Deserialize)]
struct RawInput {
    prev_out: Option<RawOutput>,
}

#[derive(Deserialize)]
struct RawOutput {
    addr: Option<String>,
    value: i64,
}

impl RawTransaction {
    fn into_transfer(self) -> Option<Transfer> {
        let senders: HashSet<_> = self
            .inputs
            .iter()
            .map(|input| input.prev_out.as_ref())
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .filter_map(|output| output.addr.as_deref())
            .collect();

        // Outputs back to a sending address are change, not money that moved...
        let moved_sats = self
            .out
            .iter()
            .filter(|output| output.addr.as_deref().is_none_or(|addr| !senders.contains(addr)))
            .map(|output| output.value)
            .sum();

        Some(Transfer {
            txid: self.hash,
            moved_sats,
        })
    }
}
