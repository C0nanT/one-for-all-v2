use app::modules::accounts_payable::models::{PayableAccount, PayableAccountPayment};
use app::seeders;
use app::shared::User;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

const PAGE: &str = "/accounts-payable";

async fn operator() -> laravel::Result<User> {
    create!(User::factory() {}).await
}

fn travel_to(app: &Application, instant: &str) -> laravel::Result<()> {
    app.travel_to(instant.parse::<Timestamp>()?);

    Ok(())
}

async fn visit(app: &Application, query: &str) -> laravel::Result<TestResponse> {
    let user = operator().await?;

    Ok(app.get(format!("{PAGE}{query}")).acting_as(&user).await)
}

async fn assert_opens_on(app: &Application, query: &str, period: &str) -> laravel::Result<()> {
    visit(app, query)
        .await?
        .assert_ok()
        .assert_inertia()
        .component("AccountsPayable")
        .equals("period", period)
        .equals("min_period", "2025-09");

    Ok(())
}

#[laravel::test]
async fn without_a_period_the_page_opens_on_the_previous_month(app: Application) -> laravel::Result<()> {
    travel_to(&app, "2026-03-15T12:00:00Z")?;

    assert_opens_on(&app, "", "2026-02").await?;
    assert_opens_on(&app, "?period=", "2026-02").await
}

#[laravel::test]
async fn late_on_the_last_day_the_month_is_still_the_one_in_brasilia(app: Application) -> laravel::Result<()> {
    // 22:30 on 28 February in America/Sao_Paulo.
    travel_to(&app, "2026-03-01T01:30:00Z")?;

    assert_opens_on(&app, "", "2026-01").await
}

#[laravel::test]
async fn in_january_the_previous_month_is_december(app: Application) -> laravel::Result<()> {
    travel_to(&app, "2026-01-10T12:00:00Z")?;

    assert_opens_on(&app, "", "2025-12").await
}

#[laravel::test]
async fn the_default_month_is_never_before_september_2025(app: Application) -> laravel::Result<()> {
    travel_to(&app, "2025-09-10T12:00:00Z")?;

    assert_opens_on(&app, "", "2025-09").await
}

#[laravel::test]
async fn every_period_format_leads_to_the_month(app: Application) -> laravel::Result<()> {
    for query in ["?period=2026-02", "?period=2026-02-15", "?period=01-02-2026"] {
        assert_opens_on(&app, query, "2026-02").await?;
    }

    Ok(())
}

#[laravel::test]
async fn months_before_september_2025_and_far_ahead_are_served(app: Application) -> laravel::Result<()> {
    assert_opens_on(&app, "?period=2024-05", "2024-05").await?;
    assert_opens_on(&app, "?period=2040-12", "2040-12").await
}

#[laravel::test]
async fn an_invalid_period_is_refused(app: Application) -> laravel::Result<()> {
    for period in [
        "february",
        "2026-13",
        "2026-02-30",
        "2026-2",
        "02-2026",
        "2026-02-15-01",
        "+026-02",
    ] {
        visit(&app, &format!("?period={period}")).await?.assert_status(422);
    }

    Ok(())
}

#[laravel::test]
async fn a_new_account_shows_up_unpaid_in_every_month(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let month = format!("{PAGE}?period=2026-02");

    app.post(PAGE)
        .acting_as(&user)
        .from(&month)
        .form([("name", "  Water  ")])
        .await
        .assert_redirect_to(&month)
        .assert_redirect_back_without_errors();

    app.assert_database_has("payable_accounts", json!({ "name": "Water", "deleted_at": null }))
        .await;

    for query in ["?period=2026-02", "?period=2031-07"] {
        app.get(format!("{PAGE}{query}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .has_count("accounts", 1)
            .equals("accounts.0.name", "Water")
            .equals("accounts.0.status", "unpaid");
    }

    Ok(())
}

#[laravel::test]
async fn creating_an_account_is_confirmed_on_the_page(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    let created = app
        .post(PAGE)
        .acting_as(&user)
        .from(PAGE)
        .form([("name", "Water")])
        .await;

    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&created)
        .await
        .assert_inertia()
        .flash("success", "Account created.");

    Ok(())
}

#[laravel::test]
async fn an_account_needs_a_name_of_at_most_80_characters(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    for name in ["", "   ", &"a".repeat(81)] {
        app.post(PAGE)
            .acting_as(&user)
            .from(PAGE)
            .form([("name", name)])
            .await
            .assert_invalid(&["name"]);
    }

    app.assert_database_empty("payable_accounts").await;

    app.post(PAGE)
        .acting_as(&user)
        .from(PAGE)
        .form([("name", "a".repeat(80).as_str())])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_count("payable_accounts", 1).await;

    Ok(())
}

#[laravel::test]
async fn two_accounts_may_share_a_name(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    for _ in 0..2 {
        app.post(PAGE)
            .acting_as(&user)
            .from(PAGE)
            .form([("name", "Water")])
            .await
            .assert_redirect_back_without_errors();
    }

    app.assert_database_count("payable_accounts", 2).await;

    Ok(())
}

#[laravel::test]
async fn creating_an_account_needs_a_login(app: Application) {
    app.post(PAGE)
        .form([("name", "Water")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_empty("payable_accounts").await;
}

#[laravel::test]
async fn accounts_are_listed_by_name_and_then_by_creation(app: Application) -> laravel::Result<()> {
    let water = create!(PayableAccount::factory() { name: "Water" }).await?;
    let first = create!(PayableAccount::factory() { name: "Internet" }).await?;
    let second = create!(PayableAccount::factory() { name: "Internet" }).await?;

    visit(&app, "")
        .await?
        .assert_inertia()
        .has_count("accounts", 3)
        .equals("accounts.0.id", first.id)
        .equals("accounts.1.id", second.id)
        .equals("accounts.2.id", water.id);

    Ok(())
}

#[laravel::test]
async fn a_deleted_account_is_not_listed(app: Application) -> laravel::Result<()> {
    create!(PayableAccount::factory() { name: "Water" }).await?;
    create!(PayableAccount::factory() {
        name: "Gym",
        deleted_at: laravel::now(),
    })
    .await?;

    visit(&app, "")
        .await?
        .assert_inertia()
        .has_count("accounts", 1)
        .equals("accounts.0.name", "Water");

    Ok(())
}

#[laravel::test]
async fn the_seeder_creates_only_the_missing_accounts(app: Application) -> laravel::Result<()> {
    create!(PayableAccount::factory() { name: "Aluguel" }).await?;
    create!(PayableAccount::factory() {
        name: "Celesc",
        deleted_at: laravel::now(),
    })
    .await?;

    app.seed(seeders::payable_accounts).await;
    app.seed(seeders::payable_accounts).await;

    app.assert_database_count("payable_accounts", 13).await;
    app.assert_database_has("payable_accounts", json!({ "name": "Comida / Flash" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_default_seeder_creates_no_accounts(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.assert_database_empty("payable_accounts").await;

    Ok(())
}

fn url_of(account_id: u64) -> String {
    format!("{PAGE}/{account_id}")
}

/// An account that `payer` paid 120.50 for in February 2026.
async fn paid_account(name: &str, payer: &User) -> laravel::Result<PayableAccount> {
    let account = create!(PayableAccount::factory() { name: name }).await?;
    create!(PayableAccountPayment::factory() {
        payable_account_id: account.id,
        payer_id: Some(payer.id),
        amount: "120.50".parse::<Decimal>()?,
        period: date(2026, 2, 1),
    })
    .await?;

    Ok(account)
}

#[laravel::test]
async fn renaming_an_account_keeps_its_payments_and_status(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = paid_account("Water", &user).await?;
    let month = format!("{PAGE}?period=2026-02");

    let renamed = app
        .put(url_of(water.id))
        .acting_as(&user)
        .from(&month)
        .form([("name", "  Water and sewage  ")])
        .await;
    renamed.assert_redirect_to(&month).assert_redirect_back_without_errors();

    app.get(&month)
        .acting_as(&user)
        .with_cookies_from(&renamed)
        .await
        .assert_inertia()
        .flash("success", "Account renamed.")
        .has_count("accounts", 1)
        .equals("accounts.0.id", water.id)
        .equals("accounts.0.name", "Water and sewage")
        .equals("accounts.0.status", "paid")
        .equals("accounts.0.payment.amount", "120.50");

    Ok(())
}

#[laravel::test]
async fn renaming_needs_a_name_of_at_most_80_characters(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = create!(PayableAccount::factory() { name: "Water" }).await?;

    for name in ["", "   ", &"a".repeat(81)] {
        app.put(url_of(water.id))
            .acting_as(&user)
            .from(PAGE)
            .form([("name", name)])
            .await
            .assert_invalid(&["name"]);
    }

    app.assert_database_has("payable_accounts", json!({ "id": water.id, "name": "Water" }))
        .await;

    app.put(url_of(water.id))
        .acting_as(&user)
        .from(PAGE)
        .form([("name", "a".repeat(80).as_str())])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has("payable_accounts", json!({ "id": water.id, "name": "a".repeat(80) }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_deleted_account_leaves_every_month_but_its_payments_still_count(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let gym = paid_account("Gym", &user).await?;
    let month = format!("{PAGE}?period=2026-02");

    let deleted = app.delete(url_of(gym.id)).acting_as(&user).from(&month).await;
    deleted.assert_redirect_to(&month);

    app.get(&month)
        .acting_as(&user)
        .with_cookies_from(&deleted)
        .await
        .assert_inertia()
        .flash("success", "Account deleted.")
        .has_count("accounts", 0)
        .equals("summary.total", "120.50")
        .equals("summary.payers.0.id", user.id)
        .equals("summary.payers.0.amount", "120.50");

    app.get(format!("{PAGE}?period=2031-07"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("accounts", 0);

    // The deletion is logical: the account and its history stay in the database.
    app.assert_database_has("payable_accounts", json!({ "id": gym.id, "name": "Gym" }))
        .await;
    app.assert_database_has("payable_account_payments", json!({ "payable_account_id": gym.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_deleted_account_cannot_be_renamed_paid_or_deleted_again(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let gym = create!(PayableAccount::factory() { name: "Gym" }).await?;

    app.delete(url_of(gym.id))
        .acting_as(&user)
        .from(PAGE)
        .await
        .assert_redirect_to(PAGE);

    for account_id in [gym.id, 999_999_999] {
        // An invalid name is a 404 too: there is nothing to correct.
        for name in ["Pool", ""] {
            app.put(url_of(account_id))
                .acting_as(&user)
                .from(PAGE)
                .form([("name", name)])
                .await
                .assert_status(404);
        }

        app.post(format!("{}/payments", url_of(account_id)))
            .acting_as(&user)
            .from(PAGE)
            .form([("amount", "0"), ("period", "2026-02")])
            .await
            .assert_status(404);

        app.delete(url_of(account_id)).acting_as(&user).await.assert_status(404);
    }

    app.assert_database_has("payable_accounts", json!({ "id": gym.id, "name": "Gym" }))
        .await;
    app.assert_database_empty("payable_account_payments").await;

    Ok(())
}

#[laravel::test]
async fn renaming_and_deleting_need_a_login(app: Application) -> laravel::Result<()> {
    let water = create!(PayableAccount::factory() { name: "Water" }).await?;

    app.put(url_of(water.id))
        .form([("name", "Pool")])
        .await
        .assert_redirect_to("/login");
    app.delete(url_of(water.id)).await.assert_redirect_to("/login");

    app.assert_database_has(
        "payable_accounts",
        json!({ "id": water.id, "name": "Water", "deleted_at": null }),
    )
    .await;

    Ok(())
}
