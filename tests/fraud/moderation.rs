use app::modules::accounts::User;
use app::modules::fraud::{Report, ReportStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/admin/reports").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn only_moderators_see_the_queue(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/reports").acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn moderators_see_pending_reports_with_the_private_contact(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    Report::factory().create().contact("victime@example.org").await?;
    Report::factory().approved().create().await?;

    app.get("/admin/reports")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Fraud/Moderation")
        .equals("status", "pending")
        .equals("counts", json!({ "pending": 1, "approved": 1, "rejected": 0 }))
        .has_count("reports", 1)
        .equals("reports.0.contact", "victime@example.org");

    Ok(())
}

#[laravel::test]
async fn moderators_publish_or_reject_reports(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let report = Report::factory().create().await?;

    app.put(format!("/admin/reports/{}", report.id))
        .from("/admin/reports")
        .acting_as(&admin)
        .json(json!({ "status": "approved" }))
        .await
        .assert_redirect_to("/admin/reports");

    let report = Report::find_or_fail(report.id).await?;
    assert_eq!(report.status, ReportStatus::Approved);
    assert!(report.reviewed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_publish_reports(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let report = Report::factory().create().await?;

    app.put(format!("/admin/reports/{}", report.id))
        .acting_as(&user)
        .json(json!({ "status": "approved" }))
        .await
        .assert_forbidden();

    assert_eq!(Report::find_or_fail(report.id).await?.status, ReportStatus::Pending);

    Ok(())
}
