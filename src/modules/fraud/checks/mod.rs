mod bitcoin;
mod ethereum;
mod phones;
mod tron;
pub mod websites;

use serde::{Deserialize, Serialize};

use crate::modules::fraud::Checks;
use crate::modules::fraud::{Category, Report, ReportStatus, Target};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    Low,
    Medium,
    High,
    Critical,
}

impl Risk {
    pub fn label(self) -> &'static str {
        match self {
            Risk::Low => "Aucun signal négatif",
            Risk::Medium => "Prudence",
            Risk::High => "Risque élevé",
            Risk::Critical => "Fraude signalée",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Signal {
    pub risk: Risk,
    pub message: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Fact {
    pub label: String,
    pub value: String,
}

/// What the outside world says about a value, gathered from blockchains, registries and lists.
#[derive(Default)]
pub struct Findings {
    pub facts: Vec<Fact>,
    pub signals: Vec<Signal>,
}

impl Findings {
    pub fn fact(&mut self, label: &str, value: impl Into<String>) {
        self.facts.push(Fact {
            label: label.to_owned(),
            value: value.into(),
        });
    }

    pub fn signal(&mut self, risk: Risk, message: impl Into<String>) {
        self.signals.push(Signal {
            risk,
            message: message.into(),
        });
    }

    fn unavailable(&mut self, source: &str, error: laravel::Error) {
        tracing::warn!(source, %error, "check source unavailable");
        self.fact(source, "indisponible pour le moment");
    }
}

#[derive(Debug, Serialize)]
pub struct PublishedReport {
    pub category: String,
    pub description: String,
    pub evidence: Option<String>,
    pub reported_at: String,
}

#[derive(Debug, Serialize)]
pub struct Check {
    pub target: Target,
    pub target_label: &'static str,
    pub value: String,
    pub risk: Risk,
    pub risk_label: &'static str,
    pub signals: Vec<Signal>,
    pub facts: Vec<Fact>,
    pub reports: Vec<PublishedReport>,
    pub pending_reports: u64,
}

pub async fn run(target: Target, value: &str, config: &Checks) -> laravel::Result<Check> {
    let mut findings = Findings::default();

    let lookup = match target {
        Target::Bitcoin => bitcoin::address_findings(value, &mut findings).await,
        Target::Ethereum => ethereum::address_findings(value, &mut findings).await,
        Target::Tron => tron::address_findings(value, &mut findings).await,
        Target::Website => websites::domain_findings(value, config, &mut findings).await,
        Target::Phone => {
            phones::findings(value, &mut findings);
            Ok(())
        }
        Target::Email => {
            email_findings(value, &mut findings);
            Ok(())
        }
        Target::Telegram => {
            websites::impersonation_findings(value, "Ce compte", &mut findings);
            Ok(())
        }
    };
    if let Err(error) = lookup {
        findings.unavailable("Données externes", error);
    }

    let reports = Report::query()
        .filter(Report::about(target, value) & Report::status.eq(ReportStatus::Approved))
        .order_by(Report::created_at.desc())
        .limit(20)
        .get()
        .await?;

    let pending_reports = Report::query()
        .filter(Report::about(target, value) & Report::status.eq(ReportStatus::Pending))
        .count()
        .await?;

    match reports.len() {
        0 => {}
        count @ 1..=2 => findings.signal(
            Risk::High,
            format!("Signalé comme frauduleux par {count} personne(s), signalement vérifié."),
        ),
        count => findings.signal(
            Risk::Critical,
            format!("Signalé comme frauduleux par {count} personnes, signalements vérifiés."),
        ),
    }

    let risk = findings
        .signals
        .iter()
        .map(|signal| signal.risk)
        .max()
        .unwrap_or(Risk::Low);
    findings.signals.sort_by_key(|signal| std::cmp::Reverse(signal.risk));

    Ok(Check {
        target,
        target_label: target.label(),
        value: value.to_owned(),
        risk,
        risk_label: risk.label(),
        signals: findings.signals,
        facts: findings.facts,
        reports: reports.iter().map(published).collect(),
        pending_reports,
    })
}

fn published(report: &Report) -> PublishedReport {
    PublishedReport {
        category: report.category.label().to_owned(),
        description: report.description.clone(),
        evidence: report.evidence.clone(),
        reported_at: report.created_at.strftime("%d/%m/%Y").to_string(),
    }
}

/// Recognises what was typed and returns it in the form reports are stored under.
pub fn identify(input: &str, phone_region: &str) -> Option<(Target, String)> {
    let input = input.trim();
    if input.is_empty() || input.len() > 512 {
        return None;
    }

    telegram_handle(input)
        .map(|handle| (Target::Telegram, handle))
        .or_else(|| email(input).map(|email| (Target::Email, email)))
        .or_else(|| crypto_address(input))
        .or_else(|| phones::normalize(input, phone_region).map(|phone| (Target::Phone, phone)))
        .or_else(|| websites::domain(input).map(|domain| (Target::Website, domain)))
}

/// Like `identify`, for a value whose kind the reporter already chose.
pub fn normalize(target: Target, input: &str, phone_region: &str) -> Option<String> {
    match identify(input, phone_region) {
        Some((found, value)) if found == target => Some(value),
        _ => None,
    }
}

fn telegram_handle(input: &str) -> Option<String> {
    let handle = input
        .strip_prefix('@')
        .or_else(|| input.strip_prefix("https://t.me/"))
        .or_else(|| input.strip_prefix("t.me/"))?
        .trim_end_matches('/');

    let valid = (5..=32).contains(&handle.len()) && handle.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    valid.then(|| format!("@{}", handle.to_lowercase()))
}

fn email(input: &str) -> Option<String> {
    let (name, domain) = input.split_once('@')?;
    let valid = !name.is_empty()
        && !input.contains(char::is_whitespace)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.');
    valid.then(|| input.to_lowercase())
}

fn crypto_address(input: &str) -> Option<(Target, String)> {
    if let Some(hex) = input.strip_prefix("0x").or_else(|| input.strip_prefix("0X")) {
        let valid = hex.len() == 40 && hex.chars().all(|c| c.is_ascii_hexdigit());
        return valid.then(|| (Target::Ethereum, format!("0x{}", hex.to_lowercase())));
    }

    let lowercase = input.to_lowercase();
    if lowercase.starts_with("bc1") {
        let (hrp, _, _) = bech32::segwit::decode(&lowercase).ok()?;
        return (hrp.as_str() == "bc").then_some((Target::Bitcoin, lowercase));
    }

    let payload = bs58::decode(input).with_check(None).into_vec().ok()?;
    match (payload.len(), payload.first()) {
        (21, Some(0x00 | 0x05)) => Some((Target::Bitcoin, input.to_owned())),
        (21, Some(0x41)) => Some((Target::Tron, input.to_owned())),
        _ => None,
    }
}

fn email_findings(value: &str, findings: &mut Findings) {
    let Some((name, domain)) = value.split_once('@') else {
        return;
    };

    findings.fact("Domaine", domain);
    websites::impersonation_findings(domain, "Ce domaine", findings);
    if websites::is_free_mail(domain) {
        websites::impersonation_findings(name, "Cette adresse gratuite", findings);
    }
}

pub fn categories() -> Vec<serde_json::Value> {
    Category::ALL
        .iter()
        .map(|category| serde_json::json!({ "value": category, "label": category.label() }))
        .collect()
}

pub fn targets() -> Vec<serde_json::Value> {
    Target::ALL
        .iter()
        .map(|target| serde_json::json!({ "value": target, "label": target.label() }))
        .collect()
}
