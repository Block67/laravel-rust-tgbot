use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;

use crate::modules::fraud::checks::Findings;

const MEMPOOL_API: &str = "https://mempool.space/api";

pub async fn address_findings(address: &str, findings: &mut Findings) -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Address {
        chain_stats: Stats,
    }

    #[derive(Deserialize)]
    struct Stats {
        funded_txo_sum: i64,
        spent_txo_sum: i64,
        tx_count: i64,
    }

    let stats = client::get(format!("{MEMPOOL_API}/address/{{address}}"))
        .url_parameters([("address", address)])
        .timeout(8.seconds())
        .ensure_successful()
        .await?
        .json::<Address>()?
        .chain_stats;

    let btc = |sats: i64| format!("{:.8} BTC", sats as f64 / 1e8);
    findings.fact("Solde", btc(stats.funded_txo_sum - stats.spent_txo_sum));
    findings.fact("Total reçu", btc(stats.funded_txo_sum));
    findings.fact("Transactions", stats.tx_count.to_string());

    Ok(())
}
