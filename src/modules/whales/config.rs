use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Whales {
    /// The smallest transfer, in BTC, the bot records at all.
    #[env("WHALE_MIN_BTC", default = 50)]
    pub min_btc: i64,

    /// The smallest transfer, in BTC, posted to the channel.
    #[env("WHALE_CHANNEL_MIN_BTC", default = 100)]
    pub channel_min_btc: i64,
}
