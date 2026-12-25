use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// A recurring account. Deletion is logical, and no query or route binding filters it for you.
#[model]
pub struct PayableAccount {
    pub id: u64,
    pub name: String,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(PayableAccount)]
pub struct PayableAccountFactory;

impl PayableAccountFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PayableAccount> {
        create!(PayableAccount { name: fake.name() })
    }
}
