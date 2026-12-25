use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;
use std::collections::HashMap;

use crate::models::{PayableAccount, PayableAccountPayment, User};
use crate::period;

#[laravel::query]
pub struct PeriodQuery {
    period: Option<String>,
}

#[derive(Serialize)]
struct AccountRow {
    id: u64,
    name: String,
    status: &'static str,
    payment: Option<PaymentRow>,
}

#[derive(Serialize)]
struct PaymentRow {
    id: u64,
    amount: Decimal,
    payer: Option<Payer>,
    /// `YYYY-MM`
    period: String,
}

#[derive(Serialize)]
struct Payer {
    id: u64,
    name: String,
}

#[derive(Serialize)]
struct UserOption {
    id: u64,
    name: String,
    email: String,
}

impl PaymentRow {
    fn new(payment: PayableAccountPayment) -> Self {
        Self {
            id: payment.id,
            amount: payment.amount,
            payer: payment.payer.as_ref().map(|payer| Payer {
                id: payer.id,
                name: payer.name.clone(),
            }),
            period: period::format(payment.period),
        }
    }

    fn status(&self) -> &'static str {
        if self.amount.is_zero() { "paid_zero" } else { "paid" }
    }
}

#[laravel::input(fills = PayableAccount)]
#[validate(anyone)]
pub struct NewAccount {
    #[validate(required, max_length(80))]
    name: String,
}

pub async fn index(Query(query): Query<PeriodQuery>) -> laravel::Result<Page> {
    let period = match query.period {
        Some(text) => period::parse(&text).ok_or_else(|| laravel::abort_with(422, "Invalid period."))?,
        None => period::default()?,
    };

    let mut payments: HashMap<u64, PayableAccountPayment> = PayableAccountPayment::query()
        .with(PayableAccountPayment::payer)
        .filter(PayableAccountPayment::period.eq(period))
        .get()
        .await?
        .into_iter()
        .map(|payment| (payment.payable_account_id, payment))
        .collect();

    let mut accounts: Vec<AccountRow> = PayableAccount::query()
        .filter(PayableAccount::deleted_at.is_null())
        .order_by(PayableAccount::name)
        .order_by(PayableAccount::id)
        .get()
        .await?
        .into_iter()
        .map(|account| {
            let payment = payments.remove(&account.id).map(PaymentRow::new);

            AccountRow {
                id: account.id,
                name: account.name,
                status: payment.as_ref().map_or("unpaid", PaymentRow::status),
                payment,
            }
        })
        .collect();
    // Stable, so each group stays in name order.
    accounts.sort_by_key(|account| account.payment.is_some());

    let users: Vec<UserOption> = User::query()
        .order_by(User::name)
        .order_by(User::id)
        .get()
        .await?
        .into_iter()
        .map(|user| UserOption {
            id: user.id,
            name: user.name,
            email: user.email,
        })
        .collect();

    head::merge(Head::new().title("Accounts payable"));

    Ok(inertia::render(
        "AccountsPayable",
        props! {
            period => period::format(period),
            min_period => period::format(period::MINIMUM),
            accounts => accounts,
            users => users,
        },
    ))
}

pub async fn store(Valid(account): Valid<NewAccount>) -> laravel::Result<Redirect> {
    create!(PayableAccount { ..account }).await?;

    inertia::flash("success", "Account created.")?;

    Ok(Redirect::back())
}
