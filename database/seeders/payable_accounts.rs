use laravel::db::seeder;
use laravel::model::create;

use crate::modules::accounts_payable::models::PayableAccount;

const NAMES: [&str; 13] = [
    "Aluguel",
    "Celesc",
    "Internet Casa",
    "Unimed",
    "Uniodonto Conan",
    "Cartão Conan",
    "Cartão Emilly",
    "Transporte Conan",
    "Transporte Emilly",
    "Internet Cell Conan",
    "Internet Cell Emilly",
    "Comida / Flash",
    "Outros gastos Emilly",
];

/// The v1 accounts, for a database that starts empty: run `db:seed payable_accounts`, and not on an
/// imported database. A name that already exists, even on a deleted account, is left alone.
#[seeder]
pub async fn payable_accounts() -> laravel::Result<()> {
    let existing: Vec<String> = PayableAccount::all()
        .await?
        .into_iter()
        .map(|account| account.name)
        .collect();

    for name in NAMES {
        if !existing.iter().any(|existing| existing == name) {
            create!(PayableAccount { name: name }).await?;
        }
    }

    Ok(())
}
