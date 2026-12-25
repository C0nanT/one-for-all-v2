use laravel::db;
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

impl PayableAccount {
    pub(in crate::modules::accounts_payable) fn is_active() -> db::Condition {
        Self::deleted_at.is_null()
    }

    /// A deleted account answers 404 to any operation on it.
    pub(in crate::modules::accounts_payable) fn abort_if_deleted(&self) -> laravel::Result<()> {
        laravel::abort_if(self.deleted_at.is_some(), 404)
    }
}

#[factory(PayableAccount)]
pub struct PayableAccountFactory;

impl PayableAccountFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PayableAccount> {
        create!(PayableAccount { name: fake.name() })
    }
}
