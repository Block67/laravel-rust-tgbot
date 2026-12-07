use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

use crate::modules::fraud::checks::{Findings, Risk};

const USDT: &str = "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t";

pub async fn address_findings(address: &str, findings: &mut Findings) -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Accounts {
        data: Vec<Account>,
    }

    #[derive(Deserialize)]
    struct Account {
        #[serde(default)]
        balance: i64,
        create_time: Option<i64>,
        #[serde(default)]
        trc20: Vec<HashMap<String, String>>,
    }

    let accounts: Accounts = client::get("https://api.trongrid.io/v1/accounts/{address}")
        .url_parameters([("address", address)])
        .timeout(8.seconds())
        .ensure_successful()
        .await?
        .json()?;

    let Some(account) = accounts.data.into_iter().next() else {
        findings.fact("Compte", "jamais activé (aucune transaction)");
        return Ok(());
    };

    findings.fact("Solde TRX", format!("{:.2} TRX", account.balance as f64 / 1e6));

    let usdt = account
        .trc20
        .iter()
        .find_map(|token| token.get(USDT))
        .and_then(|amount| amount.parse::<u128>().ok());
    findings.fact("Solde USDT", format!("{:.2} USDT", usdt.unwrap_or(0) as f64 / 1e6));

    if let Some(created) = account.create_time {
        let days = (laravel::now().timestamp().as_millisecond() - created) / 86_400_000;
        findings.fact("Compte créé", format!("il y a {days} jours"));
        if days < 7 {
            findings.signal(
                Risk::Medium,
                format!("Compte créé il y a {days} jours : les arnaqueurs changent souvent d'adresse."),
            );
        }
    }

    Ok(())
}
