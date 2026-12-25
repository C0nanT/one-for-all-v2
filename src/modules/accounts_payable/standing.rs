use serde::Serialize;

use crate::modules::accounts_payable::models::{PayableAccount, PayableAccountPayment};
use crate::modules::accounts_payable::period;

pub(crate) struct MonthStanding {
    /// `YYYY-MM`
    pub(crate) period: String,
    pub(crate) counts: Counts,
}

/// How the accounts stand in one month.
#[derive(Serialize)]
pub(crate) struct Counts {
    paid: u64,
    unpaid: u64,
    paid_zero: u64,
}

impl Counts {
    /// Payments of deleted accounts still count as settled, while only active accounts make up the
    /// total, so `unpaid` can come out short and stops at zero.
    fn new(active_accounts: u64, payments: &[PayableAccountPayment]) -> Self {
        let settled = payments.len() as u64;
        let paid_zero = payments.iter().filter(|payment| payment.amount.is_zero()).count() as u64;

        Self {
            paid: settled - paid_zero,
            unpaid: active_accounts.saturating_sub(settled),
            paid_zero,
        }
    }
}

/// The standing of the month the screens open on when none is asked for.
pub(crate) async fn default_month_standing() -> laravel::Result<MonthStanding> {
    let period = period::default()?;

    let payments = PayableAccountPayment::query()
        .filter(PayableAccountPayment::period.eq(period))
        .get()
        .await?;
    let active_accounts = PayableAccount::query()
        .filter(PayableAccount::is_active())
        .count()
        .await?;

    Ok(MonthStanding {
        period: period::format(period),
        counts: Counts::new(active_accounts, &payments),
    })
}
