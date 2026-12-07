use crate::modules::fraud::checks::{Findings, Risk};

/// The number in international E.164 form, when it is a valid phone number.
pub fn normalize(input: &str, region: &str) -> Option<String> {
    let allowed = input.chars().all(|c| c.is_ascii_digit() || " +-.()".contains(c));
    let digits = input.chars().filter(char::is_ascii_digit).count();
    if !allowed || !(7..=15).contains(&digits) {
        return None;
    }

    let number = phonenumber::parse(region.parse().ok(), input).ok()?;
    phonenumber::is_valid(&number).then(|| number.format().mode(phonenumber::Mode::E164).to_string())
}

pub fn findings(value: &str, findings: &mut Findings) {
    let Ok(number) = phonenumber::parse(None, value) else {
        return;
    };

    findings.fact(
        "Format international",
        number.format().mode(phonenumber::Mode::International).to_string(),
    );
    if let Some(country) = number.country().id() {
        findings.fact("Pays", format!("{country:?} (+{})", number.country().code()));
    }

    let kind = match number.number_type(&phonenumber::metadata::DATABASE) {
        phonenumber::Type::Mobile => Some("Mobile"),
        phonenumber::Type::FixedLine => Some("Fixe"),
        phonenumber::Type::FixedLineOrMobile => Some("Fixe ou mobile"),
        phonenumber::Type::Voip => Some("Numéro virtuel (VoIP)"),
        phonenumber::Type::PremiumRate => Some("Numéro surtaxé"),
        phonenumber::Type::TollFree => Some("Numéro gratuit"),
        _ => None,
    };
    if let Some(kind) = kind {
        findings.fact("Type de ligne", kind);
    }

    match number.number_type(&phonenumber::metadata::DATABASE) {
        phonenumber::Type::Voip => findings.signal(
            Risk::Medium,
            "Numéro virtuel (VoIP) : facile à créer en masse, souvent utilisé pour les arnaques.",
        ),
        phonenumber::Type::PremiumRate => {
            findings.signal(Risk::Medium, "Numéro surtaxé : rappeler ce numéro peut coûter cher.")
        }
        _ => {}
    }
}
