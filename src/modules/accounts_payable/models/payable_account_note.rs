use laravel::db;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use super::PayableAccount;
use crate::shared::User;

/// A one-off expense written down against an account. It never counts towards the totals, and
/// deletion is logical: no query or route binding filters it for you.
#[model]
pub struct PayableAccountNote {
    pub id: u64,
    pub payable_account_id: u64,
    /// The author, chosen on the form.
    pub user_id: u64,
    pub text: String,
    pub amount: Decimal,
    pub date: Date,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub payable_account: BelongsTo<PayableAccount>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl PayableAccountNote {
    pub(in crate::modules::accounts_payable) fn is_active() -> db::Condition {
        Self::deleted_at.is_null()
    }

    /// A deleted note answers 404 to any operation on it.
    pub(in crate::modules::accounts_payable) fn abort_if_deleted(&self) -> laravel::Result<()> {
        laravel::abort_if(self.deleted_at.is_some(), 404)
    }
}
