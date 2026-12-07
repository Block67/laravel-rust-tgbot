use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Telegram {
    /// The bot token given by @BotFather.
    #[env("TELEGRAM_BOT_TOKEN", default = "")]
    pub bot_token: String,

    /// The secret Telegram sends back with every webhook call.
    #[env("TELEGRAM_WEBHOOK_SECRET", default = "")]
    pub webhook_secret: String,

    /// The channel that receives every alert, like `@my_whales` or `-100123…`.
    #[env("TELEGRAM_CHANNEL_ID")]
    pub channel_id: Option<String>,
}
