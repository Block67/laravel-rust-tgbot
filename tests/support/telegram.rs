use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

pub const BOT_TOKEN: &str = "123456:test-token";
pub const WEBHOOK_SECRET: &str = "webhook-secret";

pub fn signed_init_data(user_id: i64, auth_date: i64) -> String {
    let user = format!(r#"{{"id":{user_id},"first_name":"Ada","username":"ada"}}"#);
    let fields = [
        ("auth_date", auth_date.to_string()),
        ("query_id", "AAE".to_owned()),
        ("user", user),
    ];

    let data_check_string = fields
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("\n");

    let mut secret = Hmac::<Sha256>::new_from_slice(b"WebAppData").unwrap();
    secret.update(BOT_TOKEN.as_bytes());
    let mut signature = Hmac::<Sha256>::new_from_slice(&secret.finalize().into_bytes()).unwrap();
    signature.update(data_check_string.as_bytes());
    let hash = hex::encode(signature.finalize().into_bytes());

    form_urlencoded::Serializer::new(String::new())
        .extend_pairs(fields.iter().map(|(key, value)| (*key, value.as_str())))
        .append_pair("hash", &hash)
        .finish()
}
