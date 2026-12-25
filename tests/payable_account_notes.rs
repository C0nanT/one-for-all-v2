use app::modules::accounts_payable::models::{PayableAccount, PayableAccountNote};
use app::shared::User;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

const PAGE: &str = "/accounts-payable?period=2026-02";
const NOTES: &str = "/payable-account-notes";

async fn operator() -> laravel::Result<User> {
    create!(User::factory() { name: "Operator" }).await
}

async fn account(name: &str) -> laravel::Result<PayableAccount> {
    create!(PayableAccount::factory() { name: name }).await
}

async fn deleted_account() -> laravel::Result<PayableAccount> {
    let mut account = account("Old gym").await?;
    update!(account {
        deleted_at: Some(laravel::now().timestamp())
    })
    .await?;

    Ok(account)
}

async fn note(account: &PayableAccount, author: &User, text: &str, on: Date) -> laravel::Result<PayableAccountNote> {
    create!(PayableAccountNote {
        payable_account_id: account.id,
        user_id: author.id,
        text: text,
        amount: Decimal::from(10),
        date: on,
    })
    .await
}

fn url(note: &PayableAccountNote) -> String {
    format!("{NOTES}/{}", note.id)
}

#[laravel::test]
async fn the_page_lists_the_notes_of_its_month_from_newest_to_oldest(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    note(&water, &user, "Before", date(2026, 1, 31)).await?;
    note(&water, &user, "First day", date(2026, 2, 1)).await?;
    note(&water, &user, "Last day, older", date(2026, 2, 28)).await?;
    note(&water, &user, "Last day, newer", date(2026, 2, 28)).await?;
    note(&water, &user, "After", date(2026, 3, 1)).await?;

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("notes", 3)
        .equals("notes.0.text", "Last day, newer")
        .equals("notes.1.text", "Last day, older")
        .equals("notes.2.text", "First day")
        .equals("notes.0.date", "2026-02-28")
        .equals("notes.0.amount", "10.00")
        .equals("notes.0.payable_account_id", water.id)
        .equals("notes.0.account_name", "Water")
        .equals("notes.0.author.id", user.id)
        .equals("notes.0.author.name", "Operator");

    Ok(())
}

#[laravel::test]
async fn the_form_date_starts_on_today_in_brasilia(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    app.travel_to("2026-03-01T01:30:00Z".parse::<Timestamp>()?);

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("today", "2026-02-28");

    Ok(())
}

#[laravel::test]
async fn a_note_is_created_for_the_chosen_author_without_changing_the_totals(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let other = create!(User::factory() { name: "Other" }).await?;
    let water = account("Water").await?;

    let created = app
        .post(NOTES)
        .acting_as(&user)
        .from(PAGE)
        .form([
            ("payable_account_id", water.id.to_string()),
            ("user_id", other.id.to_string()),
            ("text", "Extra bottle".to_owned()),
            ("amount", "12.5".to_owned()),
            ("date", "2026-02-10".to_owned()),
        ])
        .await;
    created.assert_redirect_to(PAGE).assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&created)
        .await
        .assert_inertia()
        .flash("success", "Note created.")
        .equals("notes.0.text", "Extra bottle")
        .equals("notes.0.amount", "12.50")
        .equals("notes.0.author.name", "Other")
        .equals("summary.total", "0.00")
        .has_count("summary.payers", 0)
        .equals("accounts.0.status", "unpaid");

    Ok(())
}

#[laravel::test]
async fn a_note_requires_every_field(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    app.post(NOTES)
        .acting_as(&user)
        .from(PAGE)
        .form([("text", "")])
        .await
        .assert_invalid(&["payable_account_id", "user_id", "text", "amount", "date"]);

    app.assert_database_count("payable_account_notes", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_note_rejects_invalid_values(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let too_long = "a".repeat(1001);

    for (field, value) in [
        ("payable_account_id", "999999999"),
        ("user_id", "999999999"),
        ("text", too_long.as_str()),
        ("amount", "-1"),
        ("amount", "1.001"),
        ("amount", "1000000000000"),
        ("date", "2026-02-30"),
    ] {
        let mut form = [
            ("payable_account_id", water.id.to_string()),
            ("user_id", user.id.to_string()),
            ("text", "Valid".to_owned()),
            ("amount", "1".to_owned()),
            ("date", "2026-02-10".to_owned()),
        ];
        form.iter_mut().find(|(name, _)| *name == field).unwrap().1 = value.to_owned();

        app.post(NOTES)
            .acting_as(&user)
            .from(PAGE)
            .form(form)
            .await
            .assert_invalid(&[field]);
    }

    app.assert_database_count("payable_account_notes", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_note_cannot_be_created_on_or_moved_to_a_deleted_account(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let gym = deleted_account().await?;
    let existing = note(&water, &user, "Kept", date(2026, 2, 10)).await?;

    app.post(NOTES)
        .acting_as(&user)
        .from(PAGE)
        .form([
            ("payable_account_id", gym.id.to_string()),
            ("user_id", user.id.to_string()),
            ("text", "Refused".to_owned()),
            ("amount", "1".to_owned()),
            ("date", "2026-02-10".to_owned()),
        ])
        .await
        .assert_invalid(&["payable_account_id"]);

    app.put(url(&existing))
        .acting_as(&user)
        .from(PAGE)
        .form([("payable_account_id", gym.id.to_string())])
        .await
        .assert_invalid(&["payable_account_id"]);

    app.assert_database_count("payable_account_notes", 1).await;
    app.assert_database_has(
        "payable_account_notes",
        json!({ "id": existing.id, "payable_account_id": water.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn editing_changes_only_the_fields_sent(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let existing = note(&water, &user, "Before", date(2026, 2, 10)).await?;

    let saved = app
        .put(url(&existing))
        .acting_as(&user)
        .from(PAGE)
        .form([("text", "After")])
        .await;
    saved.assert_redirect_to(PAGE).assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&saved)
        .await
        .assert_inertia()
        .flash("success", "Note saved.")
        .equals("notes.0.text", "After")
        .equals("notes.0.amount", "10.00")
        .equals("notes.0.date", "2026-02-10")
        .equals("notes.0.payable_account_id", water.id)
        .equals("notes.0.author.id", user.id);

    app.put(url(&existing))
        .acting_as(&user)
        .from(PAGE)
        .form([("amount", "")])
        .await
        .assert_invalid(&["amount"]);

    Ok(())
}

#[laravel::test]
async fn a_note_of_a_deleted_account_stays_listed_and_editable(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let gym = deleted_account().await?;
    let existing = note(&gym, &user, "Before", date(2026, 2, 10)).await?;

    app.put(url(&existing))
        .acting_as(&user)
        .from(PAGE)
        .form([("payable_account_id", gym.id.to_string()), ("text", "After".to_owned())])
        .await
        .assert_redirect_back_without_errors();

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("notes.0.text", "After")
        .equals("notes.0.payable_account_id", gym.id)
        .equals("notes.0.account_name", json!(null));

    Ok(())
}

#[laravel::test]
async fn deleting_is_logical_and_a_deleted_note_is_not_found(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let existing = note(&water, &user, "Gone", date(2026, 2, 10)).await?;

    let deleted = app.delete(url(&existing)).acting_as(&user).from(PAGE).await;
    deleted.assert_redirect_to(PAGE);

    app.get(PAGE)
        .acting_as(&user)
        .with_cookies_from(&deleted)
        .await
        .assert_inertia()
        .flash("success", "Note deleted.")
        .has_count("notes", 0);
    app.assert_database_count("payable_account_notes", 1).await;

    app.put(url(&existing))
        .acting_as(&user)
        .form([("text", "")])
        .await
        .assert_not_found();
    app.delete(url(&existing)).acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn note_operations_require_login(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let water = account("Water").await?;
    let existing = note(&water, &user, "Kept", date(2026, 2, 10)).await?;

    app.post(NOTES).await.assert_redirect_to("/login");
    app.put(url(&existing)).await.assert_redirect_to("/login");
    app.delete(url(&existing)).await.assert_redirect_to("/login");

    Ok(())
}
