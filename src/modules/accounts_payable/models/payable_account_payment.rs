use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

use super::PayableAccount;
use crate::shared::User;

/// What was paid for an account in one month, at most once. Deleting it is permanent, so the month
/// can be paid again.
#[model]
pub struct PayableAccountPayment {
    pub id: u64,
    pub payable_account_id: u64,
    pub payer_id: Option<u64>,
    pub amount: Decimal,
    /// The first day of the month.
    pub period: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub payable_account: BelongsTo<PayableAccount>,
    #[belongs_to]
    pub payer: BelongsTo<Option<User>>,
}

#[factory(PayableAccountPayment)]
pub struct PayableAccountPaymentFactory;

impl PayableAccountPaymentFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<PayableAccountPayment> {
        create!(PayableAccountPayment {
            payable_account: PayableAccount::factory(),
            payer_id: None::<u64>,
            amount: Decimal::from(0),
            period: date(2026, 1, 1),
        })
    }
}
