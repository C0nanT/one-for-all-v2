use app::models::{PayableAccount, PayableAccountPayment, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

const PAGE: &str = "/accounts-payable?period=2026-02";

async fn operator() -> laravel::Result<User> {
    create!(User::factory() { name: "Operator" }).await
}

async fn account(name: &str) -> laravel::Result<PayableAccount> {
    create!(PayableAccount::factory() { name: name }).await
}

fn payments_of(account_id: u64) -> String {
    format!("/accounts-payable/{account_id}/payments")
}

async fn pay(
    app: &Application,
    user: &User,
    account: &PayableAccount,
    amount: &str,
    payer_id: &str,
    period: &str,
) -> TestResponse {
    app.post(payments_of(account.id))
        .acting_as(user)
        .from(PAGE)
        .form([("amount", amount), ("payer_id", payer_id), ("period", period)])
        .await
}

#[laravel::test]
async fn a_payment_marks_the_account_paid_in_its_month_only(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;

    pay(&app, &user, &water, "1500.5", &user.id.to_string(), "2026-02")
        .await
        .assert_redirect_to(PAGE)
        .assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("accounts.0.status", "paid")
        .equals("accounts.0.payment.amount", "1500.50")
        .equals("accounts.0.payment.period", "2026-02")
        .equals("accounts.0.payment.payer.id", user.id)
        .equals("accounts.0.payment.payer.name", "Operator");

    app.get("/accounts-payable?period=2026-03")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("accounts.0.status", "unpaid")
        .equals("accounts.0.payment", json!(null));

    Ok(())
}

#[laravel::test]
async fn a_payment_is_confirmed_on_the_page(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;

    let paid = pay(&app, &user, &water, "10", &user.id.to_string(), "2026-02").await;

    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&paid)
        .await
        .assert_inertia()
        .flash("success", "Payment saved.");

    Ok(())
}

#[laravel::test]
async fn a_payment_dated_mid_month_is_stored_on_the_first(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;

    pay(&app, &user, &water, "10", &user.id.to_string(), "2026-02-15")
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "payable_account_payments",
        json!({ "payable_account_id": water.id, "period": "2026-02-01" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_second_payment_in_the_month_is_refused(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let payer = user.id.to_string();

    pay(&app, &user, &water, "10", &payer, "2026-02").await;
    let second = pay(&app, &user, &water, "20", &payer, "2026-02-20").await;

    second.assert_redirect_to(PAGE).assert_invalid(&["period"]);

    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&second)
        .await
        .assert_inertia()
        .equals("errors.period", "The period has already been taken.")
        .equals("accounts.0.payment.amount", "10.00");

    app.assert_database_count("payable_account_payments", 1).await;

    Ok(())
}

#[laravel::test]
async fn zero_without_a_payer_means_no_charge(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;

    pay(&app, &user, &water, "0.00", "", "2026-02")
        .await
        .assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("accounts.0.status", "paid_zero")
        .equals("accounts.0.payment.amount", "0.00")
        .equals("accounts.0.payment.payer", json!(null));

    Ok(())
}

#[laravel::test]
async fn zero_with_a_payer_keeps_the_payer(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;

    pay(&app, &user, &water, "0", &user.id.to_string(), "2026-02")
        .await
        .assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("accounts.0.status", "paid_zero")
        .equals("accounts.0.payment.payer.id", user.id);

    Ok(())
}

#[laravel::test]
async fn a_positive_amount_needs_a_payer(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;

    pay(&app, &user, &water, "0.01", "", "2026-02")
        .await
        .assert_invalid(&["payer_id"]);

    app.assert_database_empty("payable_account_payments").await;

    Ok(())
}

#[laravel::test]
async fn a_bad_amount_or_payer_is_refused(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let payer = user.id.to_string();

    for amount in ["", "abc", "-1", "1.500", "1000000000000.00"] {
        pay(&app, &user, &water, amount, &payer, "2026-02")
            .await
            .assert_invalid(&["amount"]);
    }

    pay(&app, &user, &water, "10", "999999999", "2026-02")
        .await
        .assert_invalid(&["payer_id"]);

    app.assert_database_empty("payable_account_payments").await;

    pay(&app, &user, &water, "999999999999.99", &payer, "2026-02")
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn a_payment_needs_a_valid_period(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let payer = user.id.to_string();

    for period in ["", "february", "2026-13", "02-2026"] {
        pay(&app, &user, &water, "10", &payer, period)
            .await
            .assert_invalid(&["period"]);
    }

    app.post(payments_of(water.id))
        .acting_as(&user)
        .from(PAGE)
        .form([("amount", "10"), ("payer_id", payer.as_str())])
        .await
        .assert_invalid(&["period"]);

    app.assert_database_empty("payable_account_payments").await;

    Ok(())
}

#[laravel::test]
async fn a_deleted_or_unknown_account_cannot_be_paid(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let gym = create!(PayableAccount::factory() {
        name: "Gym",
        deleted_at: laravel::now(),
    })
    .await?;

    for account_id in [gym.id, 999_999_999] {
        for amount in ["0", "-1"] {
            app.post(payments_of(account_id))
                .acting_as(&user)
                .form([("amount", amount), ("period", "2026-02")])
                .await
                .assert_status(404);
        }
    }

    app.assert_database_empty("payable_account_payments").await;

    Ok(())
}

#[laravel::test]
async fn paying_needs_a_login(app: Application) -> laravel::Result<()> {
    let water = account("Water").await?;

    app.post(payments_of(water.id))
        .form([("amount", "0"), ("period", "2026-02")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_empty("payable_account_payments").await;

    Ok(())
}

#[laravel::test]
async fn unpaid_accounts_come_first_and_each_group_is_by_name(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    for (name, amount) in [("Rent", None), ("Gym", Some(0)), ("Water", None), ("Energy", Some(90))] {
        let account = account(name).await?;

        if let Some(amount) = amount {
            create!(PayableAccountPayment::factory() {
                payable_account_id: account.id,
                amount: Decimal::from(amount),
                period: date(2026, 2, 1),
            })
            .await?;
        }
    }

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("accounts.0.name", "Rent")
        .equals("accounts.1.name", "Water")
        .equals("accounts.2.name", "Energy")
        .equals("accounts.2.status", "paid")
        .equals("accounts.3.name", "Gym")
        .equals("accounts.3.status", "paid_zero");

    Ok(())
}

#[laravel::test]
async fn every_user_can_be_picked_as_payer_by_name(app: Application) -> laravel::Result<()> {
    let zoe = create!(User::factory() { name: "Zoe" }).await?;
    let ana = create!(User::factory() { name: "Ana" }).await?;

    app.get(PAGE)
        .acting_as(&zoe)
        .await
        .assert_inertia()
        .has_count("users", 2)
        .equals("users.0", json!({ "id": ana.id, "name": "Ana", "email": ana.email }))
        .equals("users.1.id", zoe.id);

    Ok(())
}
