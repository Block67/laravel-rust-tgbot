use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::modules::accounts::User;
use crate::modules::fraud::{Report, ReportPolicy, ReportStatus};

#[laravel::query]
pub struct Filters {
    #[default]
    pub status: ReportStatus,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReviewReport {
    pub status: ReportStatus,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>, filters: Query<Filters>) -> laravel::Result<Page> {
    user.authorize(ReportPolicy::review, ()).await?;

    let reports = Report::query()
        .filter(Report::status.eq(filters.status))
        .order_by(Report::created_at.desc())
        .limit(100)
        .get()
        .await?;

    let mut counts = serde_json::Map::new();
    for status in [ReportStatus::Pending, ReportStatus::Approved, ReportStatus::Rejected] {
        let count = Report::query().filter(Report::status.eq(status)).count().await?;
        counts.insert(json!(status).as_str().unwrap_or_default().to_owned(), json!(count));
    }

    Ok(inertia::render(
        "Fraud/Moderation",
        props! {
            status => filters.status,
            counts => counts,
            reports => reports.iter().map(row).collect::<Vec<_>>(),
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    mut report: Report,
    Valid(form): Valid<ReviewReport>,
) -> laravel::Result<Redirect> {
    user.authorize(ReportPolicy::review, ()).await?;

    update!(report {
        status: form.status,
        reviewed_at: laravel::now(),
    })
    .await?;

    let message = match form.status {
        ReportStatus::Approved => "Signalement publié.",
        ReportStatus::Rejected => "Signalement rejeté.",
        ReportStatus::Pending => "Signalement remis en attente.",
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}

fn row(report: &Report) -> Value {
    json!({
        "id": report.id,
        "target": report.target.label(),
        "value": report.value,
        "category": report.category.label(),
        "description": report.description,
        "evidence": report.evidence,
        "contact": report.contact,
        "status": report.status,
        "created_at": report.created_at.strftime("%d/%m/%Y %H:%M").to_string(),
    })
}
