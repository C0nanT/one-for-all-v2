use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::PayableAccount;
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

    let accounts: Vec<AccountRow> = PayableAccount::query()
        .filter(PayableAccount::deleted_at.is_null())
        .order_by(PayableAccount::name)
        .order_by(PayableAccount::id)
        .get()
        .await?
        .into_iter()
        .map(|account| AccountRow {
            id: account.id,
            name: account.name,
            status: "unpaid",
        })
        .collect();

    head::merge(Head::new().title("Accounts payable"));

    Ok(inertia::render(
        "AccountsPayable",
        props! {
            period => period::format(period),
            min_period => period::format(period::MINIMUM),
            accounts => accounts,
        },
    ))
}

pub async fn store(Valid(account): Valid<NewAccount>) -> laravel::Result<Redirect> {
    create!(PayableAccount { ..account }).await?;

    inertia::flash("success", "Account created.")?;

    Ok(Redirect::back())
}
