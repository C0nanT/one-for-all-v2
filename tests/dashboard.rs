use app::modules::accounts_payable::models::{PayableAccount, PayableAccountPayment};
use app::shared::User;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

async fn operator() -> laravel::Result<User> {
    create!(User::factory() {}).await
}

async fn account() -> laravel::Result<PayableAccount> {
    create!(PayableAccount::factory() {}).await
}

async fn deleted_account() -> laravel::Result<PayableAccount> {
    create!(PayableAccount::factory() { deleted_at: laravel::now() }).await
}

async fn paid(account: &PayableAccount, amount: &str, period: Date) -> laravel::Result<()> {
    create!(PayableAccountPayment::factory() {
        payable_account_id: account.id,
        amount: amount.parse::<Decimal>()?,
        period: period,
    })
    .await?;

    Ok(())
}

fn travel_to(app: &Application, moment: &str) -> laravel::Result<()> {
    app.travel_to(moment.parse::<Timestamp>()?);

    Ok(())
}

#[laravel::test]
async fn the_previous_month_is_counted_as_paid_unpaid_and_no_charge(app: Application) -> laravel::Result<()> {
    travel_to(&app, "2026-03-10T12:00:00Z")?;
    let user = operator().await?;

    paid(&account().await?, "120.00", date(2026, 2, 1)).await?;
    paid(&account().await?, "0.01", date(2026, 2, 1)).await?;
    paid(&account().await?, "0.00", date(2026, 2, 1)).await?;
    let other_months = account().await?;
    paid(&other_months, "50.00", date(2026, 1, 1)).await?;
    paid(&other_months, "50.00", date(2026, 3, 1)).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("period", "2026-02")
        .equals("counts", json!({ "paid": 2, "unpaid": 1, "paid_zero": 1 }));

    Ok(())
}

#[laravel::test]
async fn the_month_turns_at_midnight_in_brasilia(app: Application) -> laravel::Result<()> {
    // Still 28 February there.
    travel_to(&app, "2026-03-01T01:30:00Z")?;
    let user = operator().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period", "2026-01");

    Ok(())
}

#[laravel::test]
async fn the_month_is_never_before_september_2025(app: Application) -> laravel::Result<()> {
    travel_to(&app, "2025-09-15T12:00:00Z")?;
    let user = operator().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period", "2025-09");

    Ok(())
}

#[laravel::test]
async fn a_deleted_account_with_a_payment_counts_as_settled(app: Application) -> laravel::Result<()> {
    travel_to(&app, "2026-03-10T12:00:00Z")?;
    let user = operator().await?;

    account().await?;
    account().await?;
    account().await?;
    deleted_account().await?;
    paid(&deleted_account().await?, "80.00", date(2026, 2, 1)).await?;
    paid(&deleted_account().await?, "0.00", date(2026, 2, 1)).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("counts", json!({ "paid": 1, "unpaid": 1, "paid_zero": 1 }));

    Ok(())
}

#[laravel::test]
async fn unpaid_is_never_negative(app: Application) -> laravel::Result<()> {
    travel_to(&app, "2026-03-10T12:00:00Z")?;
    let user = operator().await?;

    account().await?;
    paid(&deleted_account().await?, "80.00", date(2026, 2, 1)).await?;
    paid(&deleted_account().await?, "90.00", date(2026, 2, 1)).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("counts", json!({ "paid": 2, "unpaid": 0, "paid_zero": 0 }));

    Ok(())
}

#[laravel::test]
async fn without_accounts_every_count_is_zero(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("counts", json!({ "paid": 0, "unpaid": 0, "paid_zero": 0 }));

    Ok(())
}
