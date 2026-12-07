use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::modules::accounts::User;

/// What a report or a check is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Bitcoin,
    Ethereum,
    Tron,
    Website,
    Phone,
    Email,
    Telegram,
}

impl Target {
    pub const ALL: [Target; 7] = [
        Target::Bitcoin,
        Target::Ethereum,
        Target::Tron,
        Target::Website,
        Target::Phone,
        Target::Email,
        Target::Telegram,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Target::Bitcoin => "Adresse Bitcoin",
            Target::Ethereum => "Adresse Ethereum / EVM",
            Target::Tron => "Adresse Tron",
            Target::Website => "Site web",
            Target::Phone => "Numéro de téléphone",
            Target::Email => "Adresse e-mail",
            Target::Telegram => "Compte Telegram",
        }
    }

    /// Phone numbers and e-mails belong to people: public lists only show part of them.
    pub fn is_personal(self) -> bool {
        matches!(self, Target::Phone | Target::Email)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Phishing,
    FakeInvestment,
    FakeSupport,
    Impersonation,
    Romance,
    FakeSeller,
    Extortion,
    Other,
}

impl Category {
    pub const ALL: [Category; 8] = [
        Category::Phishing,
        Category::FakeInvestment,
        Category::FakeSupport,
        Category::Impersonation,
        Category::Romance,
        Category::FakeSeller,
        Category::Extortion,
        Category::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Phishing => "Hameçonnage (phishing)",
            Category::FakeInvestment => "Faux investissement",
            Category::FakeSupport => "Faux service client",
            Category::Impersonation => "Usurpation d'identité",
            Category::Romance => "Arnaque sentimentale",
            Category::FakeSeller => "Faux vendeur",
            Category::Extortion => "Chantage / extorsion",
            Category::Other => "Autre",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    #[default]
    Pending,
    Approved,
    Rejected,
}

#[model]
pub struct Report {
    pub id: u64,
    pub target: Target,
    pub value: String,
    pub category: Category,
    pub description: String,
    pub evidence: Option<String>,
    #[serde(skip)]
    pub contact: Option<String>,
    #[default]
    pub status: ReportStatus,
    pub reviewed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Report {
    pub fn about(target: Target, value: &str) -> laravel::db::Condition {
        Report::target.eq(target) & Report::value.eq(value)
    }

    /// The value as the public may see it: phone numbers and e-mails are partly hidden.
    pub fn public_value(&self) -> String {
        if !self.target.is_personal() {
            return self.value.clone();
        }

        mask(&self.value)
    }
}

fn mask(value: &str) -> String {
    if let Some((name, domain)) = value.split_once('@') {
        let first: String = name.chars().take(2).collect();
        return format!("{first}•••@{domain}");
    }

    let chars: Vec<char> = value.chars().collect();
    let keep = chars.len().saturating_sub(4).min(5);
    let tail: String = chars[chars.len().saturating_sub(2)..].iter().collect();
    format!("{}•••••{tail}", chars[..keep].iter().collect::<String>())
}

pub struct ReportPolicy;

#[policy]
impl ReportPolicy {
    pub fn review(user: &User) -> bool {
        user.is_admin
    }
}

#[factory(Report)]
pub struct ReportFactory;

impl ReportFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Report> {
        create!(Report {
            target: Target::Website,
            value: format!("{}.example", fake.unique().alphanumeric(10).to_lowercase()),
            category: Category::Phishing,
            description: fake.sentence(),
        })
    }

    pub fn approved(self) -> Self {
        self.state(|report, _| report.status(ReportStatus::Approved).reviewed_at(laravel::now()))
    }

    pub fn rejected(self) -> Self {
        self.state(|report, _| report.status(ReportStatus::Rejected).reviewed_at(laravel::now()))
    }

    pub fn about(self, target: Target, value: &str) -> Self {
        let value = value.to_owned();
        self.state(move |report, _| report.target(target).value(value.clone()))
    }
}
