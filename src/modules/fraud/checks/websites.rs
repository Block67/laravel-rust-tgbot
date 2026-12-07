use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::modules::fraud::Checks;
use crate::modules::fraud::checks::{Findings, Risk};

/// Brands scammers like to imitate, with the only domain that really belongs to each.
const BRANDS: [(&str, &str); 22] = [
    ("binance", "binance.com"),
    ("coinbase", "coinbase.com"),
    ("metamask", "metamask.io"),
    ("trustwallet", "trustwallet.com"),
    ("paypal", "paypal.com"),
    ("kraken", "kraken.com"),
    ("bybit", "bybit.com"),
    ("kucoin", "kucoin.com"),
    ("ledger", "ledger.com"),
    ("trezor", "trezor.io"),
    ("blockchain", "blockchain.com"),
    ("opensea", "opensea.io"),
    ("uniswap", "uniswap.org"),
    ("phantom", "phantom.app"),
    ("exodus", "exodus.com"),
    ("bitget", "bitget.com"),
    ("tether", "tether.to"),
    ("crypto", "crypto.com"),
    ("pancakeswap", "pancakeswap.finance"),
    ("telegram", "telegram.org"),
    ("whatsapp", "whatsapp.com"),
    ("western", "westernunion.com"),
];

const FREE_MAIL: [&str; 8] = [
    "gmail.com",
    "yahoo.com",
    "yahoo.fr",
    "hotmail.com",
    "hotmail.fr",
    "outlook.com",
    "proton.me",
    "icloud.com",
];

/// The host of a URL or bare domain, without `www.`, as reports store it.
pub fn domain(input: &str) -> Option<String> {
    if input.contains(char::is_whitespace) || !input.contains('.') {
        return None;
    }

    let with_scheme = if input.contains("://") {
        input.to_owned()
    } else {
        format!("https://{input}")
    };
    let url = url::Url::parse(&with_scheme).ok()?;
    let host = url.host_str()?.trim_start_matches("www.").to_lowercase();

    let tld = host.rsplit('.').next()?;
    let valid = host.contains('.') && tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic() || c == '-');
    valid.then_some(host)
}

pub fn is_free_mail(domain: &str) -> bool {
    FREE_MAIL.contains(&domain)
}

/// The part of a host its owner registered, like `example.co.uk` for `shop.example.co.uk`.
pub fn registered_domain(host: &str) -> String {
    let labels: Vec<&str> = host.split('.').collect();
    let second_level = ["co", "com", "net", "org", "gov", "ac", "edu"];
    let keep = if labels.len() > 2 && second_level.contains(&labels[labels.len() - 2]) {
        3
    } else {
        2
    };
    labels[labels.len().saturating_sub(keep)..].join(".")
}

pub async fn domain_findings(host: &str, config: &Checks, findings: &mut Findings) -> laravel::Result<()> {
    let registered = registered_domain(host);
    findings.fact("Nom de domaine", &registered);

    if host.split('.').any(|label| label.starts_with("xn--")) {
        findings.signal(
            Risk::High,
            "Le nom utilise des caractères spéciaux qui peuvent imiter un autre site (punycode).",
        );
    }
    impersonation_findings(host, "Ce site", findings);

    if let Some(key) = config.safe_browsing_key.as_deref().filter(|key| !key.is_empty()) {
        match listed_as_dangerous(host, key).await {
            Ok(true) => findings.signal(
                Risk::Critical,
                "Classé dangereux par Google Safe Browsing (phishing ou logiciel malveillant).",
            ),
            Ok(false) => findings.fact("Google Safe Browsing", "non répertorié"),
            Err(_) => findings.fact("Google Safe Browsing", "indisponible pour le moment"),
        }
    }

    match registry_record(&registered).await {
        Ok(Registry::Registered(Some(registered_at))) => {
            let days = (laravel::now().timestamp().as_second() - registered_at.as_second()) / 86_400;
            findings.fact(
                "Création du domaine",
                format!("{} (il y a {days} jours)", registered_at.strftime("%d/%m/%Y")),
            );

            if days < 30 {
                findings.signal(
                    Risk::High,
                    format!("Domaine créé il y a seulement {days} jours : typique des sites d'arnaque."),
                );
            } else if days < 180 {
                findings.signal(Risk::Medium, format!("Domaine récent (créé il y a {days} jours)."));
            }
        }
        Ok(Registry::Registered(None)) => findings.fact("Création du domaine", "inconnue"),
        Ok(Registry::Unregistered) => findings.fact("Création du domaine", "aucun : ce domaine n'est pas enregistré"),
        Err(error) => {
            tracing::warn!(%error, domain = %registered, "RDAP lookup failed");
            findings.fact("Création du domaine", "registre indisponible");
        }
    }

    Ok(())
}

/// Flags names that use a brand without belonging to it, like `binance-support.com` or `@metamask_help`.
pub fn impersonation_findings(name: &str, subject: &str, findings: &mut Findings) {
    let host = name.trim_start_matches('@').to_lowercase();
    let registered = registered_domain(&host);
    let squashed: String = host
        .chars()
        .map(|c| match c {
            '0' => 'o',
            '1' => 'l',
            '3' => 'e',
            '5' => 's',
            other => other,
        })
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.')
        .collect();
    let label = registered.split('.').next().unwrap_or_default().replace('-', "");

    for (brand, official) in BRANDS {
        if registered == official {
            findings.fact("Domaine officiel", format!("{official} appartient bien à la marque"));
            return;
        }

        if squashed.contains(brand) {
            findings.signal(
                Risk::High,
                format!("{subject} utilise le nom « {brand} » sans appartenir à {official} : usurpation probable."),
            );
            return;
        }

        if brand.len() >= 6 && distance(&label, brand) <= 2 {
            findings.signal(
                Risk::High,
                format!("{subject} ressemble fortement à {official} : faute de frappe volontaire ?"),
            );
            return;
        }
    }
}

enum Registry {
    Registered(Option<laravel::time::Timestamp>),
    Unregistered,
}

async fn registry_record(domain: &str) -> laravel::Result<Registry> {
    #[derive(Deserialize)]
    struct Rdap {
        #[serde(default)]
        events: Vec<Event>,
    }

    #[derive(Deserialize)]
    struct Event {
        #[serde(rename = "eventAction")]
        action: String,
        #[serde(rename = "eventDate")]
        date: String,
    }

    let url = format!("https://rdap.org/domain/{}", urlencoding(domain));
    let response = match client::get(&url)
        .accept("application/rdap+json")
        .timeout(8.seconds())
        .await
    {
        Ok(response) => response,
        // Some registries, like Verisign for .com, cut the connection while sending a 404 body,
        // so its status can only be read without a body...
        Err(error) => client::head(&url).timeout(8.seconds()).await.map_err(|_| error)?,
    };
    if response.status() == 404 {
        return Ok(Registry::Unregistered);
    }

    let rdap: Rdap = response.ensure_successful()?.json()?;
    let registered_at = rdap
        .events
        .iter()
        .find(|event| event.action == "registration")
        .and_then(|event| event.date.parse().ok());

    Ok(Registry::Registered(registered_at))
}

fn urlencoding(text: &str) -> String {
    form_urlencoded::byte_serialize(text.as_bytes()).collect()
}

async fn listed_as_dangerous(host: &str, key: &str) -> laravel::Result<bool> {
    #[derive(Deserialize)]
    struct Matches {
        #[serde(default)]
        matches: Vec<serde_json::Value>,
    }

    let body = json!({
        "client": { "clientId": "verification-fraude", "clientVersion": "1.0" },
        "threatInfo": {
            "threatTypes": ["MALWARE", "SOCIAL_ENGINEERING", "UNWANTED_SOFTWARE"],
            "platformTypes": ["ANY_PLATFORM"],
            "threatEntryTypes": ["URL"],
            "threatEntries": [{ "url": format!("http://{host}/") }, { "url": format!("https://{host}/") }],
        },
    });

    // The key travels in the URL, so it must never reach an error message...
    let response = client::post("https://safebrowsing.googleapis.com/v4/threatMatches:find")
        .query([("key", key)])
        .json(body)
        .timeout(8.seconds())
        .await
        .map_err(|_| laravel::Error::msg("Safe Browsing could not be reached"))?;
    if !response.successful() {
        return Err(laravel::Error::msg("Safe Browsing refused the request"));
    }

    Ok(!response.json::<Matches>()?.matches.is_empty())
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();

    for (i, ca) in a.chars().enumerate() {
        let mut current = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let substitution = previous[j] + usize::from(ca != *cb);
            current.push(substitution.min(previous[j + 1] + 1).min(current[j] + 1));
        }
        previous = current;
    }

    previous[b.len()]
}
