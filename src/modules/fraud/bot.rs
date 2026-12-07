//! The bot commands that check and report scams: /verifier, /signaler, or a value sent on its own.

use crate::modules::fraud::Checks;
use crate::modules::fraud::checks::{self, Check, Risk};
use crate::modules::telegram::{Reply, app_url, escape};

pub fn is_checkable(text: &str, config: &Checks) -> bool {
    !text.starts_with('/') && checks::identify(text, &config.phone_region).is_some()
}

pub async fn verify(input: &str, config: &Checks) -> laravel::Result<Reply> {
    if input.is_empty() {
        return Ok(Reply::text(
            "Envoie ce que tu veux vérifier, par exemple :\n/verifier bc1q…\n/verifier site-suspect.com\n/verifier +225 07 00 00 00 00",
        ));
    }

    let Some((target, value)) = checks::identify(input, &config.phone_region) else {
        return Ok(Reply::text(
            "Je ne reconnais pas ce format. J'accepte les adresses Bitcoin, Ethereum et Tron, les sites web, \
             les numéros de téléphone, les e-mails et les comptes Telegram (@nom).",
        ));
    };

    let check = checks::run(target, &value, config).await?;
    let q = encode(&value);

    Ok(Reply::text(summary(&check)).with_links(&[
        ("📄 Rapport complet", app_url(&format!("/check?q={q}"))),
        ("🚩 Signaler une arnaque", app_url(&format!("/reports/create?q={q}"))),
    ]))
}

pub fn report_link(input: &str, config: &Checks) -> Reply {
    let q = checks::identify(input, &config.phone_region)
        .map(|(_, value)| encode(&value))
        .unwrap_or_default();

    Reply::text("🚩 Merci de signaler l'arnaque : chaque signalement est vérifié avant d'être publié.")
        .with_links(&[("Remplir le signalement", app_url(&format!("/reports/create?q={q}")))])
}

fn summary(check: &Check) -> String {
    let icon = match check.risk {
        Risk::Low => "🟢",
        Risk::Medium => "🟡",
        Risk::High => "🟠",
        Risk::Critical => "🔴",
    };

    let mut text = format!(
        "{icon} <b>{}</b>\n{} : <code>{}</code>\n",
        check.risk_label,
        check.target_label,
        escape(&check.value),
    );

    for signal in &check.signals {
        text.push_str(&format!("\n⚠️ {}", escape(&signal.message)));
    }
    if !check.facts.is_empty() {
        text.push('\n');
    }
    for fact in &check.facts {
        text.push_str(&format!("\n• {} : {}", escape(&fact.label), escape(&fact.value)));
    }

    if check.pending_reports > 0 {
        text.push_str(&format!(
            "\n\n🕓 {} signalement(s) en cours de vérification.",
            check.pending_reports
        ));
    }
    if check.risk == Risk::Low {
        text.push_str("\n\nAucun signal ne garantit qu'il n'y a pas d'arnaque : ne paie jamais sous la pression.");
    }

    text
}

fn encode(value: &str) -> String {
    form_urlencoded::byte_serialize(value.as_bytes()).collect()
}
