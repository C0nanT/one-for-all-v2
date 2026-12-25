use app::modules::accounts_payable::models::{PayableAccount, PayableAccountPayment};
use app::shared::User;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};

const PAGE: &str = "/accounts-payable?period=2026-02";

async fn user(name: &str) -> laravel::Result<User> {
    create!(User::factory() { name: name }).await
}

async fn paid(amount: &str, payer: Option<&User>, period: Date) -> laravel::Result<()> {
    create!(PayableAccountPayment::factory() {
        amount: amount.parse::<Decimal>()?,
        payer_id: payer.map(|payer| payer.id),
        period: period,
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn the_total_adds_every_payment_of_the_month_to_the_cent(app: Application) -> laravel::Result<()> {
    let ana = user("Ana").await?;
    let gym = create!(PayableAccount::factory() { deleted_at: laravel::now() }).await?;

    paid("0.10", Some(&ana), date(2026, 2, 1)).await?;
    paid("0.20", None, date(2026, 2, 1)).await?;
    paid("999.99", Some(&ana), date(2026, 1, 1)).await?;
    paid("888.88", Some(&ana), date(2026, 3, 1)).await?;
    create!(PayableAccountPayment::factory() {
        payable_account_id: gym.id,
        amount: "1000.00".parse::<Decimal>()?,
        period: date(2026, 2, 1),
    })
    .await?;

    app.get(PAGE)
        .acting_as(&ana)
        .await
        .assert_inertia()
        .equals("summary.total", "1000.30");

    Ok(())
}

#[laravel::test]
async fn each_person_has_a_sum_and_a_share_from_the_largest_down(app: Application) -> laravel::Result<()> {
    let ana = user("Ana").await?;
    let bia = user("Bia").await?;
    user("Caio").await?;

    paid("100.00", Some(&ana), date(2026, 2, 1)).await?;
    paid("0.10", Some(&ana), date(2026, 2, 1)).await?;
    paid("200.20", Some(&bia), date(2026, 2, 1)).await?;
    paid("50.00", None, date(2026, 2, 1)).await?;
    paid("700.00", Some(&ana), date(2026, 1, 1)).await?;

    app.get(PAGE)
        .acting_as(&ana)
        .await
        .assert_inertia()
        .equals("summary.total", "350.30")
        .has_count("summary.payers", 2)
        .equals(
            "summary.payers.0",
            json!({ "id": bia.id, "name": "Bia", "amount": "200.20", "percentage": "66.7" }),
        )
        .equals(
            "summary.payers.1",
            json!({ "id": ana.id, "name": "Ana", "amount": "100.10", "percentage": "33.3" }),
        );

    Ok(())
}

#[laravel::test]
async fn a_month_without_payments_has_a_zero_total_and_nobody(app: Application) -> laravel::Result<()> {
    let ana = user("Ana").await?;

    app.get(PAGE)
        .acting_as(&ana)
        .await
        .assert_inertia()
        .equals("summary", json!({ "total": "0.00", "payers": [] }));

    Ok(())
}

#[laravel::test]
async fn a_payer_of_nothing_but_no_charge_has_a_zero_share(app: Application) -> laravel::Result<()> {
    let ana = user("Ana").await?;

    paid("0.00", Some(&ana), date(2026, 2, 1)).await?;

    app.get(PAGE).acting_as(&ana).await.assert_inertia().equals(
        "summary.payers",
        json!([{ "id": ana.id, "name": "Ana", "amount": "0.00", "percentage": "0.0" }]),
    );

    Ok(())
}

#[laravel::test]
async fn registering_a_payment_changes_the_summary(app: Application) -> laravel::Result<()> {
    let ana = user("Ana").await?;
    let water = create!(PayableAccount::factory() { name: "Water" }).await?;

    app.post(format!("/accounts-payable/{}/payments", water.id))
        .acting_as(&ana)
        .from(PAGE)
        .form([
            ("amount", "12.34"),
            ("payer_id", &ana.id.to_string()),
            ("period", "2026-02"),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&ana)
        .await
        .assert_inertia()
        .equals("summary.total", "12.34")
        .equals("summary.payers.0.percentage", "100.0");

    Ok(())
}
