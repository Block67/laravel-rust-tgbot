use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::modules::fraud::Checks;
use crate::modules::fraud::checks;

#[laravel::query]
pub struct CheckQuery {
    pub q: Option<String>,
}

pub async fn show(config: Section<Checks>, query: Query<CheckQuery>) -> laravel::Result<Page> {
    let q = query.q.clone().unwrap_or_default();

    let check = match checks::identify(&q, &config.phone_region) {
        Some((target, value)) => Some(checks::run(target, &value, &config).await?),
        None => None,
    };

    Ok(inertia::render("Fraud/Checks/Show", props! { q, check }))
}
