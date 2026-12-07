use app::modules::fraud::checks::identify;
use app::modules::fraud::{Report, Target};
use laravel::http::client;
use laravel::testing::prelude::*;

fn found(input: &str) -> Option<(Target, String)> {
    identify(input, "CI")
}

fn registered_days_ago(days: i64) -> serde_json::Value {
    let date = laravel::now().timestamp().checked_sub((days * 24).hours()).unwrap();
    json!({ "events": [{ "eventAction": "registration", "eventDate": date.to_string() }] })
}

#[test]
fn every_kind_of_value_is_recognised() {
    assert_eq!(
        found(" bc1QXY2KGDYGJRSQTZQ2N0YRF2493P83KKFJHX0WLH "),
        Some((Target::Bitcoin, "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh".into()))
    );
    assert_eq!(
        found("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"),
        Some((Target::Bitcoin, "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".into()))
    );
    assert_eq!(
        found("0x28C6c06298d514Db089934071355E5743bf21d60"),
        Some((Target::Ethereum, "0x28c6c06298d514db089934071355e5743bf21d60".into()))
    );
    assert_eq!(
        found("TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t"),
        Some((Target::Tron, "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t".into()))
    );
    assert_eq!(
        found("https://www.Binance-Support.com/login?x=1"),
        Some((Target::Website, "binance-support.com".into()))
    );
    assert_eq!(found("+33 6 12 34 56 78"), Some((Target::Phone, "+33612345678".into())));
    assert_eq!(found("07 07 07 07 07"), Some((Target::Phone, "+2250707070707".into())));
    assert_eq!(
        found("Arnaqueur@Gmail.com"),
        Some((Target::Email, "arnaqueur@gmail.com".into()))
    );
    assert_eq!(
        found("@Support_Wallet"),
        Some((Target::Telegram, "@support_wallet".into()))
    );
    assert_eq!(
        found("https://t.me/support_wallet"),
        Some((Target::Telegram, "@support_wallet".into()))
    );
}

#[test]
fn invalid_values_are_not_recognised() {
    assert_eq!(found(""), None);
    assert_eq!(found("bonjour tout le monde"), None);
    assert_eq!(found("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNb"), None, "bad checksum");
    assert_eq!(found("0x28C6c06298d514Db"), None);
    assert_eq!(found("12"), None);
}

#[laravel::test]
async fn a_young_lookalike_site_is_flagged(app: Application) {
    let _http = client::fake()
        .with("rdap.org/domain/binance-support.com", registered_days_ago(5))
        .prevent_stray_requests();

    app.get("/check?q=https://binance-support.com/login")
        .await
        .assert_inertia()
        .component("Fraud/Checks/Show")
        .equals("check.target", "website")
        .equals("check.value", "binance-support.com")
        .equals("check.risk", "high")
        .has_count("check.signals", 2)
        .satisfies("check.signals.0.message", |message: String| message.contains("binance"));
}

#[laravel::test]
async fn an_old_official_site_has_no_signal(app: Application) {
    let _http = client::fake()
        .with("rdap.org/domain/coinbase.com", registered_days_ago(5000))
        .prevent_stray_requests();

    app.get("/check?q=coinbase.com")
        .await
        .assert_inertia()
        .equals("check.risk", "low")
        .has_count("check.signals", 0);
}

#[laravel::test]
async fn verified_reports_make_a_value_critical(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "mempool.space/api/address/*",
            json!({ "chain_stats": { "funded_txo_sum": 250_000_000, "spent_txo_sum": 50_000_000, "tx_count": 4 } }),
        )
        .prevent_stray_requests();
    let address = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
    Report::factory()
        .approved()
        .about(Target::Bitcoin, address)
        .count(3)
        .create()
        .await?;
    Report::factory().about(Target::Bitcoin, address).create().await?;

    app.get(format!("/check?q={address}"))
        .await
        .assert_inertia()
        .equals("check.risk", "critical")
        .has_count("check.reports", 3)
        .equals("check.pending_reports", 1)
        .equals("check.facts.0.value", "2.00000000 BTC")
        .equals("check.facts.2.value", "4");

    Ok(())
}

#[laravel::test]
async fn pending_and_rejected_reports_stay_private(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("rdap.org/*", registered_days_ago(1000))
        .prevent_stray_requests();
    Report::factory()
        .about(Target::Website, "arnaque.example")
        .create()
        .await?;
    Report::factory()
        .about(Target::Website, "arnaque.example")
        .rejected()
        .create()
        .await?;

    app.get("/check?q=arnaque.example")
        .await
        .assert_inertia()
        .equals("check.risk", "low")
        .has_count("check.reports", 0)
        .equals("check.pending_reports", 1);

    Ok(())
}

#[laravel::test]
async fn ethereum_and_tron_balances_are_shown(app: Application) {
    let _http = client::fake()
        .with(
            "ethereum-rpc.publicnode.com",
            json!([
                { "id": 1, "result": "0xde0b6b3a7640000" },
                { "id": 2, "result": "0x2a" },
                { "id": 3, "result": "0x" },
                { "id": 4, "result": "0x00000000000000000000000000000000000000000000000000000000004c4b40" },
            ]),
        )
        .with(
            "api.trongrid.io/v1/accounts/*",
            json!({ "data": [{ "balance": 2_500_000, "create_time": laravel::now().timestamp().as_millisecond() - 86_400_000, "trc20": [{ "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t": "12000000" }] }] }),
        )
        .prevent_stray_requests();

    app.get("/check?q=0x28C6c06298d514Db089934071355E5743bf21d60")
        .await
        .assert_inertia()
        .equals("check.facts.0.value", "1.0000 ETH")
        .equals("check.facts.1.value", "42")
        .equals("check.facts.2.value", "Portefeuille")
        .equals("check.facts.3.value", "5.00 USDT");

    app.get("/check?q=TNXoiAJ3dct8Fjg4M9fkLFh9S2v9TXc32G")
        .await
        .assert_inertia()
        .equals("check.risk", "medium")
        .equals("check.facts.0.value", "2.50 TRX")
        .equals("check.facts.1.value", "12.00 USDT");
}

#[laravel::test]
async fn an_unreachable_source_does_not_break_the_check(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("mempool.space/*", client::response().status(503))
        .prevent_stray_requests();
    Report::factory()
        .approved()
        .about(Target::Bitcoin, "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa")
        .create()
        .await?;

    app.get("/check?q=1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa")
        .await
        .assert_inertia()
        .equals("check.risk", "high")
        .equals("check.facts.0.value", "indisponible pour le moment");

    Ok(())
}

#[laravel::test]
async fn unknown_formats_render_a_hint(app: Application) {
    app.get("/check?q=bonjour")
        .await
        .assert_inertia()
        .equals("check", json!(null));
}

fn app_with_safe_browsing() -> Application {
    app::testing::configure()
        .with_env("GOOGLE_SAFE_BROWSING_KEY", "test-key")
        .create()
}

#[laravel::test(app = app_with_safe_browsing)]
async fn a_google_listing_is_critical(app: Application) {
    let _http = client::fake()
        .with(
            "safebrowsing.googleapis.com/*",
            json!({ "matches": [{ "threatType": "SOCIAL_ENGINEERING" }] }),
        )
        .with("rdap.org/*", registered_days_ago(1000))
        .prevent_stray_requests();

    app.get("/check?q=phishing.example")
        .await
        .assert_inertia()
        .equals("check.risk", "critical");
}

#[laravel::test]
async fn an_unregistered_domain_is_reported_as_such(app: Application) {
    let _http = client::fake()
        .with(
            "rdap.org/*",
            client::response().status(404).json(json!({ "errorCode": 404 })),
        )
        .prevent_stray_requests();

    app.get("/check?q=jamais-enregistre.com")
        .await
        .assert_inertia()
        .satisfies("check.facts", |facts: Vec<serde_json::Value>| {
            facts
                .iter()
                .any(|fact| fact["value"] == "aucun : ce domaine n'est pas enregistré")
        });
}
