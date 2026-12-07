//! The bot commands that manage whale alerts: /start, /seuil, /stop and /dernieres.

use laravel::model::{create, update};

use crate::modules::telegram::webhook::Sender;
use crate::modules::telegram::{Reply, app_url};
use crate::modules::whales::{Subscriber, WhaleTransaction, thousands};

pub const APP_BUTTON: &str = "🐋 Ouvrir le tableau des baleines";

const MAX_THRESHOLD_BTC: i64 = 1_000_000;

pub async fn start(chat_id: i64, sender: Sender) -> laravel::Result<Reply> {
    let Sender { first_name, username } = sender;

    let subscriber = match subscriber(chat_id).await? {
        Some(mut subscriber) => {
            update!(subscriber {
                active: true,
                first_name: first_name.clone(),
                username: username
            })
            .await?;
            subscriber
        }
        None => {
            create!(Subscriber {
                chat_id: chat_id,
                first_name: first_name.clone(),
                username: username,
            })
            .await?
        }
    };

    let greeting = first_name.map(|name| format!("Salut {name} ! ")).unwrap_or_default();

    Ok(with_app_button(Reply::text(format!(
        "{greeting}🐋 Je surveille la blockchain Bitcoin et je te préviens dès qu'une baleine déplace au moins \
         <b>{} BTC</b>.\n\n\
         /seuil 500 — changer ton montant minimum\n\
         /dernieres — voir les dernières baleines\n\
         /stop — arrêter les alertes\n\n\
         🛡 Envoie-moi aussi une adresse crypto, un site ou un numéro : je te dis s'il a été signalé comme frauduleux.",
        thousands(subscriber.min_btc),
    ))))
}

pub async fn threshold(chat_id: i64, argument: &str, min_btc: i64) -> laravel::Result<Reply> {
    let Some(mut subscriber) = subscriber(chat_id).await? else {
        return Ok(Reply::text("Envoie d'abord /start pour t'abonner aux alertes."));
    };

    if argument.is_empty() {
        return Ok(Reply::text(format!(
            "Ton seuil actuel est de <b>{} BTC</b>.\nPour le changer : /seuil 500",
            thousands(subscriber.min_btc),
        )));
    }

    let Ok(btc) = argument.replace([' ', '\u{202f}'], "").parse::<i64>() else {
        return Ok(Reply::text("Donne un nombre entier de BTC, par exemple : /seuil 500"));
    };

    if !(min_btc..=MAX_THRESHOLD_BTC).contains(&btc) {
        return Ok(Reply::text(format!(
            "Choisis un seuil entre {} et {} BTC.",
            thousands(min_btc),
            thousands(MAX_THRESHOLD_BTC),
        )));
    }

    update!(subscriber {
        min_btc: btc,
        active: true
    })
    .await?;

    Ok(Reply::text(format!(
        "✅ C'est noté : tu seras alerté pour chaque transfert d'au moins <b>{} BTC</b>.",
        thousands(btc),
    )))
}

pub async fn stop(chat_id: i64) -> laravel::Result<Reply> {
    if let Some(mut subscriber) = subscriber(chat_id).await? {
        update!(subscriber { active: false }).await?;
    }

    Ok(Reply::text(
        "🔕 Alertes arrêtées. Envoie /start quand tu veux les réactiver.",
    ))
}

pub async fn latest() -> laravel::Result<Reply> {
    let whales = WhaleTransaction::query()
        .order_by(WhaleTransaction::block_height.desc())
        .order_by(WhaleTransaction::amount_sats.desc())
        .limit(5)
        .get()
        .await?;

    if whales.is_empty() {
        return Ok(with_app_button(Reply::text(
            "Aucune baleine repérée pour l'instant. Reste à l'affût 👀",
        )));
    }

    let lines: Vec<String> = whales.iter().map(WhaleTransaction::alert_text).collect();

    Ok(with_app_button(Reply::text(lines.join("\n\n———\n\n"))))
}

fn with_app_button(reply: Reply) -> Reply {
    reply.with_web_app(APP_BUTTON, app_url("/app"))
}

async fn subscriber(chat_id: i64) -> laravel::Result<Option<Subscriber>> {
    Subscriber::query()
        .filter(Subscriber::chat_id.eq(chat_id))
        .first()
        .await
}
