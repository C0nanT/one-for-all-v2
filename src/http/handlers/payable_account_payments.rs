use laravel::db::is_unique_violation;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Field, RuleError, ValidatesRequest, ValidationRule, invalid};

use crate::models::{PayableAccount, PayableAccountPayment, User};
use crate::money::Money;
use crate::period::{self, ValidPeriod};

#[laravel::input]
pub struct PaymentInput {
    #[validate(required, Money)]
    amount: Decimal,
    #[validate(PayerRequired, exists(User::id))]
    payer_id: Option<u64>,
    #[validate(required, ValidPeriod)]
    period: String,
}

impl ValidatesRequest for PaymentInput {
    /// Runs before validation, so a deleted account is a 404 whatever was sent.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let account: PayableAccount = request.model("payable_account").await?;
        reject_deleted(&account)?;

        Ok(true)
    }
}

impl PaymentInput {
    fn period(&self) -> laravel::Result<Date> {
        match period::parse(&self.period) {
            Some(period) => Ok(period),
            None => invalid!(period => "The period field must be a valid month."),
        }
    }
}

/// Someone has to have paid, unless nothing was charged.
struct PayerRequired;

impl ValidationRule for PayerRequired {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let charged = field
            .get("amount")
            .and_then(|amount| amount.deserialize::<Decimal>().ok())
            .is_some_and(|amount| !amount.is_zero());

        if charged && field.value.is_none_or(|payer| payer.is_null()) {
            return Err(field.reject("The payer field is required when there is an amount."));
        }

        Ok(())
    }

    fn implicit(&self) -> bool {
        true
    }
}

pub async fn store(account: PayableAccount, Valid(payment): Valid<PaymentInput>) -> laravel::Result<Redirect> {
    reject_taken_period(
        create!(PayableAccountPayment {
            payable_account_id: account.id,
            payer_id: payment.payer_id,
            period: payment.period()?,
            amount: payment.amount,
        })
        .await,
    )?;

    inertia::flash("success", "Payment saved.")?;

    Ok(Redirect::back())
}

pub async fn update(
    _account: PayableAccount,
    mut payment: PayableAccountPayment,
    Valid(input): Valid<PaymentInput>,
) -> laravel::Result<Redirect> {
    let period = input.period()?;

    reject_taken_period(
        update!(payment {
            payer_id: input.payer_id,
            period: period,
            amount: input.amount,
        })
        .await,
    )?;

    inertia::flash("success", "Payment saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(account: PayableAccount, payment: PayableAccountPayment) -> laravel::Result<Redirect> {
    reject_deleted(&account)?;
    payment.delete().await?;

    inertia::flash("success", "Payment deleted.")?;

    Ok(Redirect::back())
}

fn reject_deleted(account: &PayableAccount) -> laravel::Result<()> {
    laravel::abort_if(account.deleted_at.is_some(), 404)
}

/// The database keeps one payment per account and month, even between simultaneous requests.
fn reject_taken_period<T>(saved: laravel::Result<T>) -> laravel::Result<T> {
    match saved {
        Err(error) if is_unique_violation(&error) => invalid!(period => "The period has already been taken."),
        saved => saved,
    }
}
