use laravel::config::Section;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::validation::invalid;
use serde::Serialize;

use crate::modules::telegram::api;
use crate::modules::whales::Subscriber;
use crate::modules::whales::Whales;

const DEFAULT_MIN_BTC: i64 = 100;

#[laravel::input]
#[validate(anyone)]
pub struct EditSubscription {
    active: bool,
    #[validate(min_value(1), max_value(1_000_000))]
    min_btc: i64,
}

#[derive(Serialize)]
pub struct Subscription {
    active: bool,
    min_btc: i64,
}

impl From<&Subscriber> for Subscription {
    fn from(subscriber: &Subscriber) -> Self {
        Self {
            active: subscriber.active,
            min_btc: subscriber.min_btc,
        }
    }
}

pub async fn show(request: Request) -> laravel::Result<Json<Subscription>> {
    let user = api::mini_app_user(&request)?;

    let subscription = match find(user.id).await? {
        Some(subscriber) => Subscription::from(&subscriber),
        None => Subscription {
            active: false,
            min_btc: DEFAULT_MIN_BTC,
        },
    };

    Ok(Json(subscription))
}

pub async fn update(
    whales: Section<Whales>,
    form: ValidRequest<EditSubscription>,
) -> laravel::Result<Json<Subscription>> {
    let user = api::mini_app_user(form.request())?;

    if form.min_btc < whales.min_btc {
        invalid!(min_btc => format!("Le seuil minimum est de {} BTC.", whales.min_btc));
    }

    let subscriber = match find(user.id).await? {
        Some(mut subscriber) => {
            update!(subscriber {
                active: form.active,
                min_btc: form.min_btc
            })
            .await?;
            subscriber
        }
        None => {
            create!(Subscriber {
                chat_id: user.id,
                first_name: user.first_name,
                username: user.username,
                active: form.active,
                min_btc: form.min_btc,
            })
            .await?
        }
    };

    Ok(Json(Subscription::from(&subscriber)))
}

async fn find(chat_id: i64) -> laravel::Result<Option<Subscriber>> {
    Subscriber::query()
        .filter(Subscriber::chat_id.eq(chat_id))
        .first()
        .await
}
