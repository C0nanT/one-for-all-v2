use app::modules::accounts_payable::models::{PayableAccount, PayableAccountPayment};
use app::shared::User;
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

fn payment_of(account_id: u64, payment_id: u64) -> String {
    format!("/accounts-payable/{account_id}/payments/{payment_id}")
}

/// A payment of 10 in `month` of 2026, paid by `payer`.
async fn paid_in(account: &PayableAccount, payer: &User, month: i8) -> laravel::Result<PayableAccountPayment> {
    create!(PayableAccountPayment::factory() {
        payable_account_id: account.id,
        payer_id: payer.id,
        amount: Decimal::from(10),
        period: date(2026, month, 1),
    })
    .await
}

async fn edit(
    app: &Application,
    user: &User,
    payment: &PayableAccountPayment,
    amount: &str,
    payer_id: &str,
    period: &str,
) -> TestResponse {
    app.put(payment_of(payment.payable_account_id, payment.id))
        .acting_as(user)
        .from(PAGE)
        .form([("amount", amount), ("payer_id", payer_id), ("period", period)])
        .await
}

#[laravel::test]
async fn editing_a_payment_changes_the_amount_and_payer_in_the_same_month(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let ana = create!(User::factory() { name: "Ana" }).await?;
    let water = account("Water").await?;
    let payment = paid_in(&water, &user, 2).await?;

    let saved = edit(&app, &user, &payment, "25.5", &ana.id.to_string(), "2026-02").await;
    saved.assert_redirect_to(PAGE).assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&saved)
        .await
        .assert_inertia()
        .flash("success", "Payment saved.")
        .equals("accounts.0.payment.id", payment.id)
        .equals("accounts.0.payment.amount", "25.50")
        .equals("accounts.0.payment.payer.id", ana.id)
        .equals("accounts.0.payment.period", "2026-02");

    Ok(())
}

#[laravel::test]
async fn a_payment_can_move_to_a_free_month(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let payment = paid_in(&water, &user, 2).await?;

    edit(&app, &user, &payment, "10", &user.id.to_string(), "2026-03-20")
        .await
        .assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("accounts.0.status", "unpaid");
    app.get("/accounts-payable?period=2026-03")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("accounts.0.payment.id", payment.id);

    Ok(())
}

#[laravel::test]
async fn a_payment_cannot_move_to_a_month_already_paid(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let february = paid_in(&water, &user, 2).await?;
    paid_in(&water, &user, 3).await?;

    let saved = edit(&app, &user, &february, "20", &user.id.to_string(), "2026-03").await;

    saved.assert_redirect_to(PAGE).assert_invalid(&["period"]);

    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&saved)
        .await
        .assert_inertia()
        .equals("errors.period", "The period has already been taken.")
        .equals("accounts.0.payment.amount", "10.00");

    Ok(())
}

#[laravel::test]
async fn editing_to_zero_allows_removing_the_payer(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let payment = paid_in(&water, &user, 2).await?;

    edit(&app, &user, &payment, "0", "", "2026-02")
        .await
        .assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("accounts.0.status", "paid_zero")
        .equals("accounts.0.payment.payer", json!(null));

    Ok(())
}

#[laravel::test]
async fn editing_a_payment_validates_every_field(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let payment = paid_in(&water, &user, 2).await?;
    let payer = user.id.to_string();

    for (amount, payer_id, period, field) in [
        ("", payer.as_str(), "2026-02", "amount"),
        ("-1", payer.as_str(), "2026-02", "amount"),
        ("1.500", payer.as_str(), "2026-02", "amount"),
        ("10", "", "2026-02", "payer_id"),
        ("10", "999999999", "2026-02", "payer_id"),
        ("10", payer.as_str(), "", "period"),
        ("10", payer.as_str(), "2026-13", "period"),
    ] {
        edit(&app, &user, &payment, amount, payer_id, period)
            .await
            .assert_invalid(&[field]);
    }

    app.assert_database_has(
        "payable_account_payments",
        json!({ "id": payment.id, "payer_id": user.id, "period": "2026-02-01" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_deleted_payment_leaves_the_account_unpaid_and_payable_again(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let payment = paid_in(&water, &user, 2).await?;

    let deleted = app
        .delete(payment_of(water.id, payment.id))
        .acting_as(&user)
        .from(PAGE)
        .await;
    deleted.assert_redirect_to(PAGE);

    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&deleted)
        .await
        .assert_inertia()
        .flash("success", "Payment deleted.")
        .equals("accounts.0.status", "unpaid");
    app.assert_database_empty("payable_account_payments").await;

    pay(&app, &user, &water, "30", &user.id.to_string(), "2026-02")
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_count("payable_account_payments", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_payment_is_only_reached_through_its_own_live_account(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let energy = account("Energy").await?;
    let gym = create!(PayableAccount::factory() {
        name: "Gym",
        deleted_at: laravel::now(),
    })
    .await?;
    let of_water = paid_in(&water, &user, 2).await?;
    let of_gym = paid_in(&gym, &user, 2).await?;

    for url in [
        payment_of(energy.id, of_water.id),
        payment_of(gym.id, of_gym.id),
        payment_of(water.id, 999_999_999),
    ] {
        for amount in ["0", "-1"] {
            app.put(&url)
                .acting_as(&user)
                .form([("amount", amount), ("period", "2026-03")])
                .await
                .assert_status(404);
        }

        app.delete(&url).acting_as(&user).await.assert_status(404);
    }

    app.assert_database_has(
        "payable_account_payments",
        json!({ "id": of_water.id, "payer_id": user.id, "period": "2026-02-01" }),
    )
    .await;
    app.assert_database_count("payable_account_payments", 2).await;

    Ok(())
}

#[laravel::test]
async fn changing_a_payment_needs_a_login(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let payment = paid_in(&water, &user, 2).await?;

    app.put(payment_of(water.id, payment.id))
        .form([("amount", "0"), ("period", "2026-02")])
        .await
        .assert_redirect_to("/login");
    app.delete(payment_of(water.id, payment.id))
        .await
        .assert_redirect_to("/login");

    app.assert_database_has(
        "payable_account_payments",
        json!({ "id": payment.id, "payer_id": user.id }),
    )
    .await;

    Ok(())
}
