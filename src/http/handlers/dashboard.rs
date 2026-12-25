use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{PayableAccount, PayableAccountPayment};
use crate::period;

/// How the accounts stand in one month.
#[derive(Serialize)]
struct Counts {
    paid: usize,
    unpaid: usize,
    paid_zero: usize,
}

impl Counts {
    /// Payments of deleted accounts still count as settled, while only active accounts make up the
    /// total, so `unpaid` can come out short and stops at zero.
    fn new(active_accounts: usize, payments: &[PayableAccountPayment]) -> Self {
        let paid_zero = payments.iter().filter(|payment| payment.amount.is_zero()).count();

        Self {
            paid: payments.len() - paid_zero,
            unpaid: active_accounts.saturating_sub(payments.len()),
            paid_zero,
        }
    }
}

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let period = period::default()?;

    let payments = PayableAccountPayment::query()
        .filter(PayableAccountPayment::period.eq(period))
        .get()
        .await?;
    let active_accounts = PayableAccount::query()
        .filter(PayableAccount::deleted_at.is_null())
        .get()
        .await?;

    head::merge(Head::new().title("Dashboard"));

    Ok(inertia::render(
        "Dashboard",
        props! {
            period => period::format(period),
            counts => Counts::new(active_accounts.len(), &payments),
        },
    ))
}
