use laravel::prelude::*;

use crate::modules::accounts_payable::models::PayableAccount;

pub(super) mod accounts_payable;
pub(super) mod payable_account_notes;
pub(super) mod payable_account_payments;

/// Runs before validation, so a deleted account is a 404 whatever was sent.
async fn authorize_active_account(request: &Request) -> laravel::Result<bool> {
    let account: PayableAccount = request.model("payable_account").await?;
    account.abort_if_deleted()?;

    Ok(true)
}
