use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Subscriber {
    pub id: u64,
    pub chat_id: i64,
    pub username: Option<String>,
    pub first_name: Option<String>,
    #[default]
    pub min_btc: i64,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Subscriber)]
pub struct SubscriberFactory;

impl SubscriberFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Subscriber> {
        create!(Subscriber {
            chat_id: fake.number(100_000..=999_999_999),
            first_name: fake.first_name(),
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|subscriber, _| subscriber.active(false))
    }

    pub fn min_btc(self, min_btc: i64) -> Self {
        self.state(move |subscriber, _| subscriber.min_btc(min_btc))
    }
}
