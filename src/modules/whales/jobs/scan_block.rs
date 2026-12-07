use laravel::config::Section;
use laravel::model::create;
use laravel::queue::{Queueable, job};

use crate::modules::whales::NotifyWhale;
use crate::modules::whales::Whales;
use crate::modules::whales::bitcoin;
use crate::modules::whales::{SATS_PER_BTC, WhaleTransaction};

#[derive(Queueable)]
pub struct ScanBlock {
    pub height: i64,
}

#[job(tries = 3, backoff = [1.minutes(), 5.minutes()], timeout = 5.minutes())]
impl ScanBlock {
    async fn handle(self, whales: Section<Whales>) -> laravel::Result<()> {
        let hash = bitcoin::block_hash(self.height).await?;
        let usd_price = bitcoin::usd_price().await?;
        let min_sats = whales.min_btc * SATS_PER_BTC;

        for transfer in bitcoin::block_transfers(&hash).await? {
            if transfer.moved_sats < min_sats {
                continue;
            }

            let known = WhaleTransaction::query()
                .filter(WhaleTransaction::txid.eq(&transfer.txid))
                .exists()
                .await?;
            if known {
                continue;
            }

            let whale = create!(WhaleTransaction {
                txid: &transfer.txid,
                block_height: self.height,
                amount_sats: transfer.moved_sats,
                amount_usd: transfer.moved_sats / SATS_PER_BTC * usd_price
                    + transfer.moved_sats % SATS_PER_BTC * usd_price / SATS_PER_BTC,
            })
            .await?;

            NotifyWhale { whale }.dispatch().await?;
        }

        Ok(())
    }
}
