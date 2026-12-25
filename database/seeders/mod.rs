mod payable_accounts;

use laravel::db::seeder;

pub use payable_accounts::payable_accounts;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Ok(())
}
