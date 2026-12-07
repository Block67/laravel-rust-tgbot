use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::modules::fraud::Checks;
use crate::modules::fraud::checks;
use crate::modules::fraud::{Category, Report, Target};

#[laravel::query]
pub struct Prefill {
    pub q: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreReport {
    #[validate(invalid = "Choisis ce que tu signales.")]
    pub target: Target,
    #[validate(required.message("Indique l'adresse, le site ou le numéro."), max_length(255))]
    pub value: String,
    #[validate(invalid = "Choisis le type d'arnaque.")]
    pub category: Category,
    #[validate(
        required.message("Raconte ce qui s'est passé."),
        min_length(30).message("Donne un peu plus de détails (au moins :min caractères)."),
        max_length(5000)
    )]
    pub description: String,
    #[validate(max_length(5000))]
    pub evidence: Option<String>,
    #[validate(max_length(255))]
    pub contact: Option<String>,
    #[validate(accepted.message("Tu dois confirmer que ton signalement est sincère."))]
    pub truthful: bool,
}

pub async fn create(config: Section<Checks>, query: Query<Prefill>) -> Page {
    let prefill = query
        .q
        .as_deref()
        .and_then(|q| checks::identify(q, &config.phone_region));

    inertia::render(
        "Fraud/Reports/Create",
        props! {
            targets => checks::targets(),
            categories => checks::categories(),
            target => prefill.as_ref().map(|(target, _)| *target),
            value => prefill.map(|(_, value)| value),
        },
    )
}

pub async fn store(config: Section<Checks>, Valid(form): Valid<StoreReport>) -> laravel::Result<Redirect> {
    let Some(value) = checks::normalize(form.target, &form.value, &config.phone_region) else {
        invalid!(value => format!("Ce n'est pas un(e) {} valide.", form.target.label().to_lowercase()));
    };

    create!(Report {
        target: form.target,
        value: &value,
        category: form.category,
        description: &form.description,
        evidence: form.evidence.clone(),
        contact: form.contact.clone(),
    })
    .await?;

    inertia::flash("toast", "Merci ! Ton signalement sera publié après vérification.")?;

    let q: String = form_urlencoded::byte_serialize(value.as_bytes()).collect();
    Ok(Redirect::to(format!("/check?q={q}")))
}
