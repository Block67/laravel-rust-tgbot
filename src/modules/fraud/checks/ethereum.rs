use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::modules::fraud::checks::Findings;

const RPC: &str = "https://ethereum-rpc.publicnode.com";
const USDT: &str = "0xdac17f958d2ee523a2206206994597c13d831ec7";

pub async fn address_findings(address: &str, findings: &mut Findings) -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Reply {
        id: u8,
        result: Option<String>,
    }

    let balance_of = format!("0x70a08231{:0>64}", address.trim_start_matches("0x"));
    let calls = json!([
        { "jsonrpc": "2.0", "id": 1, "method": "eth_getBalance", "params": [address, "latest"] },
        { "jsonrpc": "2.0", "id": 2, "method": "eth_getTransactionCount", "params": [address, "latest"] },
        { "jsonrpc": "2.0", "id": 3, "method": "eth_getCode", "params": [address, "latest"] },
        { "jsonrpc": "2.0", "id": 4, "method": "eth_call", "params": [{ "to": USDT, "data": balance_of }, "latest"] },
    ]);

    let replies: Vec<Reply> = client::post(RPC)
        .json(calls)
        .timeout(8.seconds())
        .ensure_successful()
        .await?
        .json()?;
    let result = |id: u8| {
        replies
            .iter()
            .find(|reply| reply.id == id)
            .and_then(|reply| reply.result.as_deref())
    };

    if let Some(wei) = result(1).and_then(hex_amount) {
        findings.fact("Solde ETH", format!("{:.4} ETH", wei as f64 / 1e18));
    }
    if let Some(sent) = result(2).and_then(hex_amount) {
        findings.fact("Transactions envoyées", sent.to_string());
    }
    if let Some(code) = result(3) {
        findings.fact(
            "Type",
            if code == "0x" {
                "Portefeuille"
            } else {
                "Contrat intelligent"
            },
        );
    }
    if let Some(usdt) = result(4).and_then(hex_amount) {
        findings.fact("Solde USDT", format!("{:.2} USDT", usdt as f64 / 1e6));
    }

    Ok(())
}

fn hex_amount(hex: &str) -> Option<u128> {
    let digits = hex.trim_start_matches("0x").trim_start_matches('0');
    if digits.is_empty() {
        return Some(0);
    }
    u128::from_str_radix(digits, 16).ok()
}
