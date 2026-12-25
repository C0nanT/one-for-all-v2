use laravel::inertia;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};

use crate::modules::accounts_payable::models::{PayableAccount, PayableAccountNote};
use crate::modules::accounts_payable::rules::Money;
use crate::shared::User;

#[laravel::input(fills = PayableAccountNote)]
#[validate(authenticated)]
pub struct NewNote {
    #[validate(required, exists(PayableAccount::id, filter = PayableAccount::deleted_at.is_null()))]
    payable_account_id: u64,
    #[validate(required, exists(User::id))]
    user_id: u64,
    #[validate(required, max_length(1000))]
    text: String,
    #[validate(required, Money)]
    amount: Decimal,
    #[validate(required)]
    date: Date,
}

/// A field left out keeps its current value.
#[laravel::input(fills = PayableAccountNote)]
pub struct NoteChanges {
    #[validate(required)]
    payable_account_id: Sometimes<u64>,
    #[validate(required, exists(User::id))]
    user_id: Sometimes<u64>,
    #[validate(required, max_length(1000))]
    text: Sometimes<String>,
    #[validate(required, Money)]
    amount: Sometimes<Decimal>,
    #[validate(required)]
    date: Sometimes<Date>,
}

impl ValidatesRequest for NoteChanges {
    /// Runs before validation, so a deleted note is a 404 whatever was sent.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let note: PayableAccountNote = request.model("payable_account_note").await?;
        note.abort_if_deleted()?;

        Ok(true)
    }

    /// A note may stay on its account after that is deleted, but not move to a deleted one.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let note: PayableAccountNote = request.model("payable_account_note").await?;
        let allowed = PayableAccount::deleted_at.is_null() | PayableAccount::id.eq(note.payable_account_id);

        Ok(rules.field("payable_account_id", [Rule::exists(PayableAccount::id).filter(allowed)]))
    }
}

pub async fn store(Valid(note): Valid<NewNote>) -> laravel::Result<Redirect> {
    create!(PayableAccountNote { ..note }).await?;

    inertia::flash("success", "Note created.")?;

    Ok(Redirect::back())
}

pub async fn update(mut note: PayableAccountNote, Valid(changes): Valid<NoteChanges>) -> laravel::Result<Redirect> {
    update!(note { ..changes }).await?;

    inertia::flash("success", "Note saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(mut note: PayableAccountNote) -> laravel::Result<Redirect> {
    note.abort_if_deleted()?;
    update!(note {
        deleted_at: Some(laravel::now().timestamp())
    })
    .await?;

    inertia::flash("success", "Note deleted.")?;

    Ok(Redirect::back())
}
