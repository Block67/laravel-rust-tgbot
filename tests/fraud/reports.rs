use app::modules::fraud::{Report, ReportStatus, Target};
use laravel::http::client;
use laravel::testing::prelude::*;

fn report_with(value: &str, changes: serde_json::Value) -> serde_json::Value {
    let mut report = report(value);
    for (key, change) in changes.as_object().unwrap() {
        report[key] = change.clone();
    }
    report
}

fn report(value: &str) -> serde_json::Value {
    json!({
        "target": "website",
        "value": value,
        "category": "fake_investment",
        "description": "Ils promettent 30 % par semaine puis bloquent les retraits après le premier dépôt.",
        "evidence": "https://exemple.org/capture.png",
        "contact": "victime@example.org",
        "truthful": true,
    })
}

#[laravel::test]
async fn the_form_is_prefilled_from_a_check(app: Application) {
    app.get("/reports/create?q=https://www.Arnaque.example/promo")
        .await
        .assert_inertia()
        .component("Fraud/Reports/Create")
        .equals("target", "website")
        .equals("value", "arnaque.example")
        .has_count("categories", 8);
}

#[laravel::test]
async fn a_report_waits_for_moderation(app: Application) -> laravel::Result<()> {
    app.post("/reports")
        .json(report("https://www.Arnaque.example/promo"))
        .await
        .assert_redirect_to("/check?q=arnaque.example");

    let _http = client::fake()
        .with("rdap.org/*", json!({ "events": [] }))
        .prevent_stray_requests();
    app.post("/reports")
        .json(report("autre-arnaque.example"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Fraud/Checks/Show")
        .equals("check.pending_reports", 1)
        .flash("toast", "Merci ! Ton signalement sera publié après vérification.");

    let report = Report::query()
        .order_by(Report::id.asc())
        .first()
        .await?
        .expect("the report is saved");
    assert_eq!(report.target, Target::Website);
    assert_eq!(report.value, "arnaque.example");
    assert_eq!(report.status, ReportStatus::Pending);
    assert_eq!(report.contact.as_deref(), Some("victime@example.org"));

    Ok(())
}

#[laravel::test]
async fn the_value_must_match_what_is_reported(app: Application) {
    app.post("/reports")
        .json(report_with("arnaque.example", json!({ "target": "bitcoin" })))
        .await
        .assert_unprocessable()
        .assert_json_path_where("errors.value.0", |message: String| message.contains("adresse bitcoin"));

    app.assert_database_count("reports", 0).await;
}

#[laravel::test]
async fn reporters_must_describe_the_scam_and_vouch_for_it(app: Application) {
    app.post("/reports")
        .json(report_with(
            "arnaque.example",
            json!({ "description": "arnaque", "truthful": false }),
        ))
        .await
        .assert_unprocessable()
        .assert_json_path_where("errors.description.0", |message: String| {
            message.starts_with("Donne un peu plus")
        })
        .assert_json_path_where("errors.truthful.0", |message: String| message.contains("sincère"));
}

#[laravel::test]
async fn the_home_page_only_lists_published_reports_and_hides_phone_numbers(app: Application) -> laravel::Result<()> {
    Report::factory()
        .approved()
        .about(Target::Phone, "+2250707070707")
        .create()
        .await?;
    Report::factory()
        .about(Target::Website, "pas-encore-verifie.example")
        .create()
        .await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Fraud/Home")
        .equals("reports_count", 1)
        .has_count("recent", 1)
        .equals("recent.0.value", "+2250•••••07");

    Ok(())
}
