//! The v1 database is a schema of its own inside the test's database copy, reached through the `v1`
//! connection. That connection runs in a transaction that is never committed, as the default one
//! does, so the schema disappears with the test and only `v1` sees it.

use app::models::{PayableAccount, PayableAccountNote, PayableAccountPayment, TransportCard, User};
use laravel::config::database::Source;
use laravel::crypt::{self, Cipher, Encrypter};
use laravel::db::{self, AssertSqlSafe};
use laravel::http::client;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

#[path = "fixtures/laravel_php.rs"]
mod laravel_php;

// "secret-password", hashed by PHP's `password_hash`...
const V1_HASH: &str = "$2y$04$a00sXhTyLarJluVqJv6oIe39zZcRUDrmRAo3aeIuOn4SVlee0IjP2";

const TABLES: [&str; 5] = [
    "users",
    "payable_accounts",
    "payable_account_payments",
    "payable_account_notes",
    "transport_cards",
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
    CREATE TABLE transport_cards (
        id bigserial PRIMARY KEY,
        name varchar(255) NOT NULL,
        description text,
        username varchar(255) NOT NULL,
        password text NOT NULL,
        card_number varchar(255) NOT NULL,
        cpf varchar(255) NOT NULL,
        created_at timestamp(0),
        updated_at timestamp(0)
    );
    CREATE TABLE transport_card_balances (
        id bigserial PRIMARY KEY,
        transport_card_id bigint,
        snapshot_date date NOT NULL,
        balance numeric(10, 2) NOT NULL,
        card_number varchar(255) NOT NULL,
        raw_response json,
        created_at timestamp(0),
        updated_at timestamp(0)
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

/// Three cards, with ids 51, 54 and 58, and a balance. Their passwords need the key in `v1_key_app`.
async fn add_v1_cards() -> laravel::Result<()> {
    let v1 = db::connection("v1")?;
    let [plain, serialized, lookalike] = [laravel_php::PLAIN, laravel_php::SERIALIZED, laravel_php::LOOKALIKE];
    db::query!(
        v1,
        "INSERT INTO transport_cards
             (id, name, description, username, password, card_number, cpf, created_at, updated_at) VALUES
             (51, 'Jotur', 'Ida e volta', 'fulana', {plain}, '0012345678', '00000000191',
              '2026-03-19 08:00:00', '2026-06-01 09:30:00'),
             (54, 'Default', NULL, 'beltrana', {serialized}, '0087654321', '00000000272',
              '2026-03-18 13:01:02', '2026-03-18 13:01:02'),
             (58, 'Estrela', NULL, 'sicrana', {lookalike}, '0055555555', '00000000353',
              '2026-04-01 08:00:00', '2026-04-01 08:00:00')"
    )
    .insert()
    .await?;
    db::query!(
        v1,
        "INSERT INTO transport_card_balances (transport_card_id, snapshot_date, balance, card_number)
         VALUES (51, '2026-06-01', 12.34, '0012345678')"
    )
    .insert()
    .await?;

    Ok(())
}

fn app_with_v1_key(key: &str) -> Application {
    app::testing::configure().with_env("APP_KEY_V1", key).create()
}

fn v1_key_app() -> Application {
    app_with_v1_key(laravel_php::KEY)
}

fn another_key_app() -> Application {
    app_with_v1_key(&Encrypter::generate_key(Cipher::Aes256Cbc))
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

    app.command("v1:import")
        .await
        .assert_successful()
        .assert_error_output_missing("filled in");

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

#[laravel::test(app = v1_key_app)]
async fn imported_cards_reach_tacom_with_their_original_passwords(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    add_v1_cards().await?;

    app.command("v1:import").await.assert_successful();

    let card = TransportCard::find_or_fail(51).await?;
    assert_eq!(card.name, "Jotur");
    assert_eq!(card.description.as_deref(), Some("Ida e volta"));
    assert_eq!(card.username, "fulana");
    assert_eq!(card.card_number, "0012345678");
    assert_eq!(card.cpf, "00000000191");
    assert_eq!(card.created_at, at("2026-03-19T08:00:00Z"));
    assert_eq!(card.updated_at, at("2026-06-01T09:30:00Z"));
    app.assert_database_count("transport_cards", 3).await;
    app.assert_database_empty("transport_card_balances").await;

    let user = User::find_or_fail(11).await?;
    let tacom = client::fake()
        .with("*/auth2/login", json!({ "access_token": "token-ficticio" }))
        .with("*/findCartao/*", json!({ "saldo": 10 }))
        .prevent_stray_requests();
    for (id, username, password) in [
        (51, "fulana", "senha-ficticia-v1"),
        (54, "beltrana", "sênha-fictícia"),
        (58, "sicrana", r#"s:5:"abc";"#),
    ] {
        app.get(format!("/transport-card/{id}/balance"))
            .acting_as(&user)
            .await
            .assert_ok();
        tacom.assert_sent(|request| {
            request.url().ends_with("/auth2/login")
                && request.data() == json!({ "username": username, "password": password })
        });
    }

    Ok(())
}

#[laravel::test(app = v1_key_app)]
async fn only_an_exact_php_string_is_unserialized(app: Application) -> laravel::Result<()> {
    empty_v1().await?;
    let v1 = db::connection("v1")?;
    let v1_key = Encrypter::new(laravel_php::KEY, Cipher::Aes256Cbc)?;
    let passwords = [
        (r#"s:5:"senha";"#, "senha"),
        (r#"s:0:"";"#, ""),
        // The length is in bytes, and quotes aren't escaped...
        (r#"s:7:"sênha1";"#, "sênha1"),
        (r#"s:7:"a":"b;c";"#, r#"a":"b;c"#),
        (r#"s:6:"sênha1";"#, r#"s:6:"sênha1";"#),
        (r#"s:05:"senha";"#, r#"s:05:"senha";"#),
        (r#"s:5:"senha""#, r#"s:5:"senha""#),
        (r#"s:5:"senha"; "#, r#"s:5:"senha"; "#),
        (r#"s:x:"senha";"#, r#"s:x:"senha";"#),
        (r#"s:";"#, r#"s:";"#),
        ("", ""),
    ];
    for (stored, _) in passwords {
        let password = v1_key.encrypt_string(stored)?;
        db::query!(
            v1,
            "INSERT INTO transport_cards (name, username, password, card_number, cpf, created_at, updated_at)
             VALUES ('Jotur', 'fulana', {password}, '0012345678', '00000000191', now(), now())"
        )
        .insert()
        .await?;
    }

    app.command("v1:import").await.assert_successful();

    let cards = TransportCard::query().order_by(TransportCard::id).get().await?;
    assert_eq!(cards.len(), passwords.len());
    for (card, (stored, password)) in cards.iter().zip(passwords) {
        assert_eq!(crypt::decrypt_string(&card.password)?, password, "{stored}");
    }

    Ok(())
}

#[laravel::test(app = v1_key_app)]
async fn the_v1_key_is_not_accepted_outside_the_import(_app: Application) {
    assert!(crypt::decrypt_string(laravel_php::PLAIN).is_err());
}

#[laravel::test(app = another_key_app)]
async fn the_wrong_key_stops_the_import_and_names_every_card(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    add_v1_cards().await?;

    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("APP_KEY_V1: 51, 54, 58.");

    assert_nothing_imported(&app).await;

    Ok(())
}

#[laravel::test]
async fn cards_cannot_be_imported_without_the_v1_key(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    add_v1_cards().await?;

    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("APP_KEY_V1: 51, 54, 58.");

    assert_nothing_imported(&app).await;

    Ok(())
}

#[laravel::test(app = v1_key_app)]
async fn cards_that_v2_cannot_hold_stop_the_import_and_are_all_named(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    add_v1_cards().await?;
    v1("UPDATE transport_cards SET password = 'ilegivel' WHERE id = 51;
        UPDATE transport_cards SET password = substr(password, 5) WHERE id = 58;
        UPDATE transport_cards SET name = repeat('a', 81) WHERE id = 54;")
    .await?;

    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("APP_KEY_V1: 51, 58.")
        .assert_error_output_contains("CPF 14 characters): 54.")
        .assert_error_output_missing("ilegivel");

    assert_nothing_imported(&app).await;

    Ok(())
}

#[laravel::test(app = v1_key_app)]
async fn a_card_number_or_cpf_with_other_characters_is_kept_and_reported_by_id(
    app: Application,
) -> laravel::Result<()> {
    filled_v1().await?;
    add_v1_cards().await?;
    v1("UPDATE transport_cards SET cpf = '000.000.001-91' WHERE id = 51;
        UPDATE transport_cards SET card_number = '00.55-X' WHERE id = 58;")
    .await?;

    app.command("v1:import")
        .await
        .assert_successful()
        .assert_error_output_contains("Transport card 51 has")
        .assert_error_output_missing("Transport card 54 has")
        .assert_error_output_contains("Transport card 58 has")
        .assert_error_output_missing("000.000.001-91")
        .assert_error_output_missing("00.55-X");

    assert_eq!(TransportCard::find_or_fail(51).await?.cpf, "000.000.001-91");
    assert_eq!(TransportCard::find_or_fail(58).await?.card_number, "00.55-X");

    Ok(())
}

#[laravel::test(app = v1_key_app)]
async fn the_summary_shows_both_databases_without_secrets(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    add_v1_cards().await?;

    let result = app.command("v1:import").await;

    result.assert_successful();
    for table in TABLES {
        result.assert_output_contains(table);
    }
    for text in ["2026-01", "100.10", "2026-02", "1350.30"] {
        result.assert_output_contains(text);
    }
    for secret in [
        V1_HASH,
        "$2y$",
        "secret-password",
        "token-ficticio",
        laravel_php::KEY,
        laravel_php::PLAIN,
        "senha-ficticia-v1",
        "sênha-fictícia",
        "0012345678",
        "00000000191",
    ] {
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
async fn cards_and_balances_in_use_are_refused(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    let card = create!(TransportCard::factory() {}).await?;
    db::query!(
        "INSERT INTO transport_card_balances
             (transport_card_id, day, balance, card_number, fetched_at, created_at, updated_at)
         VALUES ({card.id}, '2026-06-01', 10, '0012345678', now(), now(), now())"
    )
    .insert()
    .await?;

    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("have rows: transport_cards, transport_card_balances.");

    app.assert_database_empty("users").await;

    Ok(())
}

#[laravel::test(app = v1_key_app)]
async fn a_dry_run_checks_everything_and_writes_nothing(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    add_v1_cards().await?;
    let sequence = "SELECT last_value::text || is_called::text FROM payable_accounts_id_seq";
    let before = db::default_connection()?.query(sequence).scalar::<String>().await?;

    app.command("v1:import --dry-run")
        .await
        .assert_successful()
        .assert_output_contains("1350.30")
        .assert_output_contains("transport_cards")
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
    // Notes are written after users, accounts and payments, and this one's author doesn't exist...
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
        UPDATE payable_account_notes SET text = repeat('a', 1001) WHERE id = 41;",
    )
    .await?;

    app.command("v1:import")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("first day of a month: 32, 37.")
        .assert_error_output_contains("more than 1000 characters: 41.");

    assert_nothing_imported(&app).await;

    Ok(())
}

#[laravel::test(app = v1_key_app)]
async fn missing_dates_are_filled_in_and_reported_by_table(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    add_v1_cards().await?;
    v1("UPDATE users SET created_at = NULL WHERE id = 11;
        UPDATE payable_accounts SET created_at = NULL, updated_at = NULL WHERE id IN (21, 25);
        UPDATE payable_account_payments SET updated_at = NULL WHERE id = 31;
        UPDATE payable_account_notes SET created_at = NULL WHERE id = 41;
        UPDATE transport_cards SET updated_at = NULL WHERE id = 51;")
    .await?;

    let before = laravel::now().timestamp().as_second();
    let result = app.command("v1:import").await;
    let after = laravel::now().timestamp().as_second();

    result.assert_successful();
    for (table, ids) in [
        ("users", "11"),
        ("payable_accounts", "21, 25"),
        ("payable_account_payments", "31"),
        ("payable_account_notes", "41"),
        ("transport_cards", "51"),
    ] {
        result.assert_error_output_contains(&format!(
            "Rows of {table} without a creation or update date in v1, which was filled in: {ids}."
        ));
    }

    // The other date is used when there is one...
    let user = User::find_or_fail(11).await?;
    assert_eq!([user.created_at, user.updated_at], [at("2025-02-03T04:05:06Z"); 2]);
    let payment = PayableAccountPayment::find_or_fail(31).await?;
    assert_eq!(
        [payment.created_at, payment.updated_at],
        [at("2026-01-05T08:00:00Z"); 2]
    );
    let note = PayableAccountNote::find_or_fail(41).await?;
    assert_eq!([note.created_at, note.updated_at], [at("2026-02-11T14:00:00Z"); 2]);
    let card = TransportCard::find_or_fail(51).await?;
    assert_eq!([card.created_at, card.updated_at], [at("2026-03-19T08:00:00Z"); 2]);

    // ...and the moment of the import otherwise, which the database may round up to the next second.
    for id in [21, 25] {
        let account = PayableAccount::find_or_fail(id).await?;
        assert_eq!(account.created_at, account.updated_at);
        assert!((before..=after + 1).contains(&account.created_at.as_second()));
    }
    let gym = PayableAccount::find_or_fail(25).await?;
    assert_eq!(gym.deleted_at, Some(at("2026-02-20T12:30:00Z")));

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
async fn an_imported_user_with_capitals_in_the_email_logs_in(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    v1("UPDATE users SET email = 'Bia@Example.com' WHERE id = 14").await?;
    app.command("v1:import").await.assert_successful();

    app.post("/login")
        .form([("email", "Bia@Example.com"), ("password", "secret-password")])
        .await
        .assert_authenticated_as(&User::find_or_fail(14).await?);

    Ok(())
}

#[laravel::test(app = v1_key_app)]
async fn new_rows_follow_the_imported_ids(app: Application) -> laravel::Result<()> {
    filled_v1().await?;
    add_v1_cards().await?;
    app.command("v1:import").await.assert_successful();

    assert_eq!(create_one_of_each().await?, [15, 26, 38, 47, 59]);

    Ok(())
}

#[laravel::test]
async fn new_rows_start_at_one_in_tables_that_stayed_empty(app: Application) -> laravel::Result<()> {
    empty_v1().await?;
    app.command("v1:import").await.assert_successful();

    assert_eq!(create_one_of_each().await?, [1, 1, 1, 1, 1]);

    Ok(())
}

/// The ids given to a new user, account, payment, note and card.
async fn create_one_of_each() -> laravel::Result<[u64; 5]> {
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

    let card = create!(TransportCard::factory() {}).await?;

    Ok([user.id, account.id, payment.id, note.id, card.id])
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
