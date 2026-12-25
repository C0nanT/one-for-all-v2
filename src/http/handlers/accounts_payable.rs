use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::ValidatesRequest;
use serde::Serialize;
use std::collections::HashMap;

use crate::models::{PayableAccount, PayableAccountNote, PayableAccountPayment, User};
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
struct NoteRow {
    id: u64,
    payable_account_id: u64,
    /// `None` when the account was deleted.
    account_name: Option<String>,
    author: Author,
    text: String,
    amount: Decimal,
    date: Date,
}

#[derive(Serialize)]
struct Author {
    id: u64,
    name: String,
}

impl NoteRow {
    fn new(note: PayableAccountNote) -> Self {
        Self {
            id: note.id,
            payable_account_id: note.payable_account_id,
            account_name: note
                .payable_account
                .deleted_at
                .is_none()
                .then(|| note.payable_account.name.clone()),
            author: Author {
                id: note.user.id,
                name: note.user.name.clone(),
            },
            text: note.text,
            amount: note.amount,
            date: note.date,
        }
    }
}

/// The month's notes, newest first.
async fn notes_of(period: Date) -> laravel::Result<Vec<NoteRow>> {
    let notes = PayableAccountNote::query()
        .with(PayableAccountNote::payable_account)
        .with(PayableAccountNote::user)
        .filter(PayableAccountNote::deleted_at.is_null())
        .filter(PayableAccountNote::date.ge(period))
        .filter(PayableAccountNote::date.le(period.last_of_month()))
        .order_by(PayableAccountNote::date.desc())
        .order_by(PayableAccountNote::id.desc())
        .get()
        .await?;

    Ok(notes.into_iter().map(NoteRow::new).collect())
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

/// What the month cost and who paid it.
#[derive(Serialize)]
struct Summary {
    total: Decimal,
    payers: Vec<PayerShare>,
}

#[derive(Serialize)]
struct PayerShare {
    id: u64,
    name: String,
    amount: Decimal,
    /// Of what was paid by someone, with one decimal place.
    percentage: Decimal,
}

impl Summary {
    fn new<'a>(payments: impl IntoIterator<Item = &'a PayableAccountPayment>) -> Self {
        let mut total = Decimal::from(0);
        let mut by_payer: HashMap<u64, (&str, Decimal)> = HashMap::new();

        for payment in payments {
            total = &total + &payment.amount;

            if let Some(payer) = payment.payer.as_ref() {
                let (_, amount) = by_payer.entry(payer.id).or_insert((&payer.name, Decimal::from(0)));
                *amount = &*amount + &payment.amount;
            }
        }

        let paid_by_someone: Decimal = by_payer.values().map(|(_, amount)| amount).sum();
        let percentage = |amount: &Decimal| {
            if paid_by_someone.is_zero() {
                Decimal::from(0)
            } else {
                &(amount * &Decimal::from(100)) / &paid_by_someone
            }
        };

        let mut payers: Vec<PayerShare> = by_payer
            .into_iter()
            .map(|(id, (name, amount))| PayerShare {
                id,
                name: name.to_owned(),
                percentage: percentage(&amount).round(1).with_scale(1),
                amount: amount.with_scale(2),
            })
            .collect();
        payers.sort_by(|a, b| {
            b.amount
                .cmp(&a.amount)
                .then_with(|| a.name.cmp(&b.name))
                .then(a.id.cmp(&b.id))
        });

        Self {
            total: total.with_scale(2),
            payers,
        }
    }
}

#[laravel::input(fills = PayableAccount)]
#[validate(anyone)]
pub struct NewAccount {
    #[validate(required, max_length(80))]
    name: String,
}

#[laravel::input]
pub struct AccountName {
    #[validate(required, max_length(80))]
    name: String,
}

impl ValidatesRequest for AccountName {
    /// Runs before validation, so a deleted account is a 404 whatever was sent.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let account: PayableAccount = request.model("payable_account").await?;
        account.abort_if_deleted()?;

        Ok(true)
    }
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
    let summary = Summary::new(payments.values());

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

    let notes = notes_of(period).await?;

    head::merge(Head::new().title("Accounts payable"));

    Ok(inertia::render(
        "AccountsPayable",
        props! {
            period => period::format(period),
            min_period => period::format(period::MINIMUM),
            accounts => accounts,
            summary => summary,
            notes => notes,
            today => period::today()?,
            users => users,
        },
    ))
}

pub async fn store(Valid(account): Valid<NewAccount>) -> laravel::Result<Redirect> {
    create!(PayableAccount { ..account }).await?;

    inertia::flash("success", "Account created.")?;

    Ok(Redirect::back())
}

pub async fn update(mut account: PayableAccount, Valid(input): Valid<AccountName>) -> laravel::Result<Redirect> {
    update!(account { name: input.name }).await?;

    inertia::flash("success", "Account renamed.")?;

    Ok(Redirect::back())
}

pub async fn destroy(mut account: PayableAccount) -> laravel::Result<Redirect> {
    account.abort_if_deleted()?;
    update!(account {
        deleted_at: Some(laravel::now().timestamp())
    })
    .await?;

    inertia::flash("success", "Account deleted.")?;

    Ok(Redirect::back())
}
