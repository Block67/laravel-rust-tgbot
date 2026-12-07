use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Checks {
    /// The country assumed for phone numbers typed without a `+` prefix.
    #[env("PHONE_DEFAULT_REGION", default = "CI")]
    pub phone_region: String,

    /// Optional key for Google Safe Browsing, which knows millions of phishing sites.
    #[env("GOOGLE_SAFE_BROWSING_KEY")]
    pub safe_browsing_key: Option<String>,
}
