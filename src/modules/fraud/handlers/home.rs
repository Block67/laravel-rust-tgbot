use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::modules::fraud::{Report, ReportStatus};

pub async fn show() -> laravel::Result<Page> {
    let approved = Report::query().filter(Report::status.eq(ReportStatus::Approved));

    let recent: Vec<_> = approved
        .clone()
        .order_by(Report::created_at.desc())
        .limit(6)
        .get()
        .await?
        .iter()
        .map(|report| {
            json!({
                "id": report.id,
                "target": report.target.label(),
                "value": report.public_value(),
                "category": report.category.label(),
                "reported_at": report.created_at.strftime("%d/%m/%Y").to_string(),
            })
        })
        .collect();

    Ok(inertia::render(
        "Fraud/Home",
        props! {
            reports_count => approved.count().await?,
            recent => recent,
        },
    ))
}
