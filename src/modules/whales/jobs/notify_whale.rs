use laravel::config::Section;
use laravel::queue::{Queueable, job};

use crate::modules::telegram::Telegram;
use crate::modules::whales::SendAlert;
use crate::modules::whales::Whales;
use crate::modules::whales::{Subscriber, WhaleTransaction};

#[derive(Queueable)]
pub struct NotifyWhale {
    pub whale: WhaleTransaction,
}

#[job]
impl NotifyWhale {
    async fn handle(self, telegram: Section<Telegram>, whales: Section<Whales>) -> laravel::Result<()> {
        let btc = self.whale.whole_btc();
        let text = self.whale.alert_text();

        if let Some(channel_id) = &telegram.channel_id
            && btc >= whales.channel_min_btc
        {
            SendAlert {
                chat_id: channel_id.clone(),
                text: text.clone(),
            }
            .dispatch()
            .await?;
        }

        let subscribers = Subscriber::query()
            .filter(Subscriber::active.eq(true) & Subscriber::min_btc.le(btc))
            .get()
            .await?;

        for subscriber in subscribers {
            SendAlert {
                chat_id: subscriber.chat_id.to_string(),
                text: text.clone(),
            }
            .dispatch()
            .await?;
        }

        Ok(())
    }
}
