use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

pub const SATS_PER_BTC: i64 = 100_000_000;

#[model]
pub struct WhaleTransaction {
    pub id: u64,
    pub txid: String,
    pub block_height: i64,
    pub amount_sats: i64,
    pub amount_usd: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl WhaleTransaction {
    pub fn amount_btc(&self) -> f64 {
        self.amount_sats as f64 / SATS_PER_BTC as f64
    }

    pub fn whole_btc(&self) -> i64 {
        self.amount_sats / SATS_PER_BTC
    }

    pub fn explorer_url(&self) -> String {
        format!("https://mempool.space/tx/{}", self.txid)
    }

    pub fn alert_text(&self) -> String {
        format!(
            "{} <b>{} BTC</b> déplacés\n≈ {} USD\n\nBloc #{}\n<a href=\"{}\">Voir la transaction</a>",
            self.alarm(),
            thousands_with_decimals(self.amount_btc()),
            thousands(self.amount_usd),
            thousands(self.block_height),
            self.explorer_url(),
        )
    }

    fn alarm(&self) -> &'static str {
        match self.whole_btc() {
            10_000.. => "🚨🚨🚨 🐋🐋🐋",
            1_000.. => "🚨🚨 🐋🐋",
            _ => "🚨 🐋",
        }
    }
}

pub fn thousands(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut grouped = String::new();

    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('\u{202f}');
        }
        grouped.push(digit);
    }

    if value < 0 { format!("-{grouped}") } else { grouped }
}

fn thousands_with_decimals(value: f64) -> String {
    let cents = (value * 100.0).round() as i64;

    format!("{},{:02}", thousands(cents / 100), cents % 100)
}

#[factory(WhaleTransaction)]
pub struct WhaleTransactionFactory;

impl WhaleTransactionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WhaleTransaction> {
        let btc = fake.number(100..=2_000);

        create!(WhaleTransaction {
            txid: fake.unique().alphanumeric(64).to_lowercase(),
            block_height: fake.number(900_000..=990_000),
            amount_sats: btc * SATS_PER_BTC,
            amount_usd: btc * 50_000,
        })
    }
}
