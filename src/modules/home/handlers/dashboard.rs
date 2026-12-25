use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::modules::accounts_payable;

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let standing = accounts_payable::default_month_standing().await?;

    head::merge(Head::new().title("Dashboard"));

    Ok(inertia::render(
        "Dashboard",
        props! {
            period => standing.period,
            counts => standing.counts,
        },
    ))
}
