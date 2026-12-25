//! The v1 database is a schema of its own inside the test's database copy, reached through the `v1`
//! connection. That connection runs in a transaction that is never committed, as the default one
//! does, so the schema disappears with the test and only `v1` sees it.

use app::models::{PayableAccount, PayableAccountNote, PayableAccountPayment, User};
use laravel::config::database::Source;
use laravel::db::{self, AssertSqlSafe};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

// "secret-password", hashed by PHP's `password_hash`...
const V1_HASH: &str = "$2y$04$a00sXhTyLarJluVqJv6oIe39zZcRUDrmRAo3aeIuOn4SVlee0IjP2";

const TABLES: [&str; 4] = [
    "users",
    "payable_accounts",
    "payable_account_payments",
    "payable_account_notes",
];

/// The v1 tables as its migrations leave them, without foreign keys so tests can break them.
const V1_TABLES: &str = "
    CREATE TABLE users (
        id bigserial PRIMARY KEY,
        name varchar(255) NOT NULL,
        email varchar(255) NOT NULL UNIQUE,
        email_verified_at timestamp(0),
        password varchar(255) NOT NULL,
        remember_token varchar(100),
        created_at timestamp(0),
        updated_at timestamp(0)
    );
    CREATE TABLE payable_accounts (
        id bigserial PRIMARY KEY,
        name varchar(80) NOT NULL,
        created_at timestamp(0),
        updated_at timestamp(0),
        deleted_at timestamp(0)
    );
    CREATE TABLE payable_account_payments (
        id bigserial PRIMARY KEY,
        payable_account_id bigint NOT NULL,
        amount numeric(15, 2) NOT NULL,
        payer_id bigint,
        period date NOT NULL,
        created_at timestamp(0),
        updated_at timestamp(0),
        deleted_at timestamp(0),
        UNIQUE (payable_account_id, period)
    );
    CREATE TABLE payable_account_notes (
        id bigserial PRIMARY KEY,
        payable_account_id bigint NOT NULL,
        user_id bigint NOT NULL,
        text text NOT NULL,
        amount numeric(15, 2) NOT NULL,
        date date NOT NULL,
        created_at timestamp(0),
        updated_at timestamp(0),
        deleted_at timestamp(0)
    );
";

const V1_ROWS: &str = "
    INSERT INTO users (id, name, email, password, remember_token, created_at, updated_at) VALUES
        (11, 'Ana', 'ana@example.com', '$2y$04$a00sXhTyLarJluVqJv6oIe39zZcRUDrmRAo3aeIuOn4SVlee0IjP2',
         'token-ficticio', '2025-01-02 03:04:05', '2025-02-03 04:05:06'),
        (14, 'Bia', 'bia@example.com', '$2y$04$a00sXhTyLarJluVqJv6oIe39zZcRUDrmRAo3aeIuOn4SVlee0IjP2',
         NULL, '2025-01-02 03:04:05', '2025-01-02 03:04:05');
    INSERT INTO payable_accounts (id, name, created_at, updated_at, deleted_at) VALUES
        (21, 'Agua', '2025-03-01 10:00:00', '2025-03-02 11:00:00', NULL),
        (25, 'Academia', '2025-03-01 10:00:00', '2025-03-01 10:00:00', '2026-02-20 12:30:00');
    INSERT INTO payable_account_payments
        (id, payable_account_id, amount, payer_id, period, created_at, updated_at) VALUES
        (31, 21, 100.10, 11, '2026-01-01', '2026-01-05 08:00:00', '2026-01-06 09:00:00'),
        (32, 21, 150.25, 14, '2026-02-01', '2026-02-05 08:00:00', '2026-02-05 08:00:00'),
        (37, 25, 1200.05, NULL, '2026-02-01', '2026-02-06 08:00:00', '2026-02-06 08:00:00');
    INSERT INTO payable_account_notes
        (id, payable_account_id, user_id, text, amount, date, created_at, updated_at, deleted_at) VALUES
        (41, 21, 11, 'Troca do registro', 80.50, '2026-02-10',
         '2026-02-10 13:00:00', '2026-02-11 14:00:00', NULL),
        (46, 25, 14, 'Matricula', 30.00, '2026-02-12',
         '2026-02-12 13:00:00', '2026-02-12 13:00:00', '2026-02-13 15:00:00');
";

/// Point `v1` at an empty v1 schema. Nothing here can reach the database in `V1_DATABASE_URL`: the
/// connection is registered again, aimed at the test's own database copy.
async fn empty_v1() -> laravel::Result<()> {
    let copy = db::query!("SELECT current_database()::text")
        .scalar::<String>()
        .await?
        .expect("a database is selected");
    let manager = db::manager();
    let mut config = manager.configuration(&manager.default_connection_name())?;
    config.source = match config.source {
        Source::Url(url) => Source::Url(with_database(&url, &copy)),
        _ => panic!("the test database is configured by URL"),
    };

    // Without `IF NOT EXISTS`, so a schema that already had this name would stop the test...
    let schema = format!(
        "v1_import_fixture_{}_{}",
        std::process::id(),
        laravel::now().timestamp().as_nanosecond()
    );
    manager.add_connection(
        "v1",
        config.initialize(AssertSqlSafe(format!("SET search_path TO {schema}"))),
    );
    db::connection("v1")?
        .query(AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .statement()
        .await?;

    v1(V1_TABLES).await
}

async fn filled_v1() -> laravel::Result<()> {
    empty_v1().await?;
    v1(V1_ROWS).await
}

/// Run SQL in the v1 database.
async fn v1(sql: &'static str) -> laravel::Result<()> {
    db::connection("v1")?.query(sql).unprepared().await?;

    Ok(())
}

fn with_database(url: &str, database: &str) -> String {
    let (location, options) = url.split_once('?').map_or((url, String::new()), |(location, options)| {
        (location, format!("?{options}"))
    });
    let (scheme, rest) = location.split_once("://").expect("the URL has a scheme");
    let server = rest.split_once('/').map_or(rest, |(server, _)| server);

    format!("{scheme}://{server}/{database}{options}")
}

async fn assert_nothing_imported(app: &Application) {
    for table in TABLES {
        app.assert_database_empty(table).await;
    }
}

fn at(time: &str) -> Timestamp {
    time.parse().expect("the test uses valid times")
}

#[laravel::test]
async fn users_accounts_payments_and_notes_arrive_as_they_were(app: Application) -> laravel::Result<()> {
    filled_v1().await?;

    app.command("v1:import").await.assert_successful();

    for (table, rows) in [
        ("users", 2),
        ("payable_accounts", 2),
        ("payable_account_payments", 3),
        ("payable_account_notes", 2),
    ] {
        app.assert_database_count(table, rows).await;
    }

    let ana = User::find_or_fail(11).await?;
    assert_eq!(ana.name, "Ana");
    assert_eq!(ana.email, "ana@example.com");
    assert_eq!(ana.password.as_str(), V1_HASH);
    assert!(ana.remember_token.is_none());
    assert_eq!(ana.created_at, at("2025-01-02T03:04:05Z"));
    assert_eq!(ana.updated_at, at("2025-02-03T04:05:06Z"));

    let water = PayableAccount::find_or_fail(21).await?;
    assert_eq!(water.name, "Agua");
    assert_eq!(water.deleted_at, None);
    assert_eq!(water.created_at, at("2025-03-01T10:00:00Z"));
    assert_eq!(water.updated_at, at("2025-03-02T11:00:00Z"));
    let gym = PayableAccount::find_or_fail(25).await?;
    assert_eq!(gym.deleted_at, Some(at("2026-02-20T12:30:00Z")));

    let paid = PayableAccountPayment::find_or_fail(31).await?;
    assert_eq!((paid.payable_account_id, paid.payer_id), (21, Some(11)));
    assert_eq!(paid.amount, "100.10".parse::<Decimal>()?);
    assert_eq!(paid.period, date(2026, 1, 1));
    assert_eq!(paid.created_at, at("2026-01-05T08:00:00Z"));
    assert_eq!(paid.updated_at, at("2026-01-06T09:00:00Z"));
    let unattributed = PayableAccountPayment::find_or_fail(37).await?;
    assert_eq!((unattributed.payable_account_id, unattributed.payer_id), (25, None));

    let note = PayableAccountNote::find_or_fail(41).await?;
    assert_eq!((note.payable_account_id, note.user_id), (21, 11));
    assert_eq!(note.text, "Troca do registro");
    assert_eq!(note.amount, "80.50".parse::<Decimal>()?);
    assert_eq!(note.date, date(2026, 2, 10));
    assert_eq!(note.deleted_at, None);
    assert_eq!(note.created_at, at("2026-02-10T13:00:00Z"));
    assert_eq!(note.updated_at, at("2026-02-11T14:00:00Z"));
    let deleted_note = PayableAccountNote::find_or_fail(46).await?;
    assert_eq!(deleted_note.deleted_at, Some(at("2026-02-13T15:00:00Z")));

    Ok(())
}

#[laravel::test]
async fn an_imported_user_logs_in_and_sees_the_old_total(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    app.command("v1:import").await.assert_successful();

    let login = app
        .post("/login")
        .form([("email", "ana@example.com"), ("password", "secret-password")])
        .await;
    login.assert_authenticated();

    // The deleted account's payment still counts...
    app.get("/accounts-payable?period=2026-02")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("summary.total", "1350.30")
        .has_count("accounts", 1);

    Ok(())
}

#[laravel::test]
async fn the_summary_shows_both_databases_without_secrets(app: Application) -> laravel::Result<()> {
    filled_v1().await?;

    let result = app.command("v1:import").await;

    result.assert_successful();
    for table in TABLES {
        result.assert_output_contains(table);
    }
    for text in ["2026-01", "100.10", "2026-02", "1350.30"] {
        result.assert_output_contains(text);
    }
    for secret in [V1_HASH, "$2y$", "secret-password", "token-ficticio"] {
        result.assert_output_missing(secret).assert_error_output_missing(secret);
    }

    Ok(())
}

#[laravel::test]
async fn a_database_in_use_is_refused(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    let account = create!(PayableAccount::factory() {}).await?;

    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("payable_accounts");

    app.assert_database_count("payable_accounts", 1).await;
    app.assert_model_exists(&account).await;
    app.assert_database_empty("users").await;

    Ok(())
}

#[laravel::test]
async fn a_dry_run_checks_everything_and_writes_nothing(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    let sequence = "SELECT last_value::text || is_called::text FROM payable_accounts_id_seq";
    let before = db::default_connection()?.query(sequence).scalar::<String>().await?;

    app.command("v1:import --dry-run")
        .await
        .assert_successful()
        .assert_output_contains("1350.30")
        .assert_error_output_contains("Nothing was imported.");

    assert_nothing_imported(&app).await;
    let after = db::default_connection()?.query(sequence).scalar::<String>().await?;
    assert_eq!(before, after);

    v1("UPDATE payable_account_payments SET period = '2026-02-15' WHERE id = 32").await?;
    app.command("v1:import --dry-run")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("32");

    Ok(())
}

#[laravel::test]
async fn a_failure_halfway_undoes_everything(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    // Notes are written last, and this one's author doesn't exist...
    v1("UPDATE payable_account_notes SET user_id = 999 WHERE id = 46").await?;

    app.command("v1:import").await.assert_exit_code(1);

    assert_nothing_imported(&app).await;

    Ok(())
}

#[laravel::test]
async fn a_difference_in_the_summary_undoes_everything(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    // V2 rounds the third decimal place away...
    v1(
        "ALTER TABLE payable_account_payments ALTER COLUMN amount TYPE numeric(15, 3);
        UPDATE payable_account_payments SET amount = 100.104 WHERE id = 31;",
    )
    .await?;

    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_output_contains("100.104")
        .assert_error_output_contains("doesn't match");

    assert_nothing_imported(&app).await;

    Ok(())
}

#[laravel::test]
async fn rows_that_v2_cannot_hold_stop_the_import_and_are_all_named(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    v1(
        "UPDATE payable_account_payments SET period = '2026-02-15' WHERE id IN (32, 37);
        UPDATE payable_account_notes SET text = repeat('a', 1001) WHERE id = 41;
        UPDATE users SET created_at = NULL WHERE id = 14;",
    )
    .await?;

    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("first day of a month: 32, 37.")
        .assert_error_output_contains("more than 1000 characters: 41.")
        .assert_error_output_contains("Users without a creation or update date: 14.");

    assert_nothing_imported(&app).await;

    Ok(())
}

#[laravel::test]
async fn a_payment_deleted_in_v1_is_ignored_and_reported(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    v1("UPDATE payable_account_payments SET deleted_at = '2026-02-07 08:00:00' WHERE id = 32").await?;

    app.command("v1:import")
        .await
        .assert_successful()
        .assert_output_contains("1200.05")
        .assert_error_output_contains("Ignored payments deleted in v1: 32.");

    app.assert_database_count("payable_account_payments", 2).await;
    app.assert_database_missing("payable_account_payments", json!({ "id": 32 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_email_with_capitals_is_kept_and_reported_by_id(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    v1("UPDATE users SET email = 'Bia@Example.com' WHERE id = 14").await?;

    app.command("v1:import")
        .await
        .assert_successful()
        .assert_error_output_contains("User 14 has capital letters in the e-mail")
        .assert_error_output_missing("Bia@Example.com");

    assert_eq!(User::find_or_fail(14).await?.email, "Bia@Example.com");

    Ok(())
}

#[laravel::test]
async fn new_rows_follow_the_imported_ids(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    app.command("v1:import").await.assert_successful();

    assert_eq!(create_one_of_each().await?, [15, 26, 38, 47]);

    Ok(())
}

#[laravel::test]
async fn new_rows_start_at_one_in_tables_that_stayed_empty(app: Application) -> laravel::Result<()> {
    empty_v1().await?;
    app.command("v1:import").await.assert_successful();

    assert_eq!(create_one_of_each().await?, [1, 1, 1, 1]);

    Ok(())
}

/// The ids given to a new user, account, payment and note.
async fn create_one_of_each() -> laravel::Result<[u64; 4]> {
    let user = create!(User::factory() {}).await?;
    let account = create!(PayableAccount::factory() {}).await?;
    let payment = create!(PayableAccountPayment::factory() { payable_account_id: account.id }).await?;
    let note = create!(PayableAccountNote {
        payable_account_id: account.id,
        user_id: user.id,
        text: "Nota ficticia",
        amount: "10.00".parse::<Decimal>()?,
        date: date(2026, 3, 1),
    })
    .await?;

    Ok([user.id, account.id, payment.id, note.id])
}

#[laravel::test]
async fn v1_is_read_in_read_only_mode(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    // Reading this view writes to a sequence, which PostgreSQL refuses in a read-only transaction...
    v1("CREATE SEQUENCE reads;
        ALTER TABLE users RENAME TO stored_users;
        CREATE VIEW users AS
            SELECT id, name || left(nextval('reads')::text, 0) AS name, email, email_verified_at, password,
                   created_at, updated_at
            FROM stored_users;")
    .await?;

    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("read-only transaction");

    assert_nothing_imported(&app).await;

    Ok(())
}

#[laravel::test]
async fn the_import_needs_the_v1_connection(app: Application) {
    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("V1_DATABASE_URL");

    assert_nothing_imported(&app).await;
}
