use std::collections::{BTreeMap, BTreeSet};

use laravel::Error;
use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::crypt::{self, Cipher, Encrypter};
use laravel::db::{self, AssertSqlSafe, Transaction};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::config::services::V1Config;

/// The imported tables, which have the same names in both databases.
const TABLES: [&str; 5] = [
    "users",
    "payable_accounts",
    "payable_account_payments",
    "payable_account_notes",
    "transport_cards",
];

/// Not imported, since Tacom is asked again, but it has to be empty too.
const BALANCES_TABLE: &str = "transport_card_balances";

/// The length of `payable_account_notes.text`, which had no limit in v1.
const NOTE_TEXT_LIMIT: usize = 1000;

/// The lengths of the `transport_cards` columns that are shorter than in v1.
const CARD_NAME_LIMIT: usize = 80;
const CARD_DESCRIPTION_LIMIT: usize = 500;
const CARD_NUMBER_LIMIT: usize = 50;
const CARD_CPF_LIMIT: usize = 14;

/// PostgreSQL takes at most 65,535 parameters in one statement.
const ROWS_PER_INSERT: usize = 1000;

/// Import the v1 data into this empty database, all or nothing.
#[command("v1:import")]
pub async fn import_v1(
    /// Run every check and undo the writes at the end.
    #[arg(long)]
    dry_run: bool,
    config: Section<V1Config>,
    console: &mut Console,
) -> laravel::Result<()> {
    let source = Source::read(config.key.as_deref()).await?;
    source.report(console);
    source.check()?;

    let mut tx = db::begin().await?;
    refuse_unless_empty(&mut tx).await?;
    source.write(&mut tx).await?;

    let imported = Totals::of(&mut tx, "TRUE").await?;
    let matches = compare(&source, &imported, console);

    if !matches {
        tx.rollback().await?;
        return Err(Error::msg(
            "The imported data doesn't match the v1 data. Nothing was imported.",
        ));
    }

    if dry_run {
        tx.rollback().await?;
        console.success("Dry run finished. Nothing was imported.");
        return Ok(());
    }

    // A rollback doesn't undo this, so it comes after everything that can stop the import...
    advance_sequences(&mut tx).await?;
    tx.commit().await?;
    console.success("Imported.");

    Ok(())
}

#[derive(db::FromRow)]
struct UserRow {
    id: i64,
    name: String,
    email: String,
    email_verified_at: Option<Timestamp>,
    password: String,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
}

#[derive(db::FromRow)]
struct AccountRow {
    id: i64,
    name: String,
    deleted_at: Option<Timestamp>,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
}

#[derive(db::FromRow)]
struct PaymentRow {
    id: i64,
    payable_account_id: i64,
    payer_id: Option<i64>,
    amount: Decimal,
    period: Date,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
}

#[derive(db::FromRow)]
struct NoteRow {
    id: i64,
    payable_account_id: i64,
    user_id: i64,
    text: String,
    amount: Decimal,
    date: Date,
    deleted_at: Option<Timestamp>,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
}

#[derive(db::FromRow)]
struct CardRow {
    id: i64,
    name: String,
    description: Option<String>,
    username: String,
    /// The ciphertext, made with the v1 key when read and with this application's key when written.
    password: String,
    card_number: String,
    cpf: String,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
}

/// What v1 holds, read in one go.
struct Source {
    users: Vec<UserRow>,
    accounts: Vec<AccountRow>,
    payments: Vec<PaymentRow>,
    /// Payments with a logical deletion, which v2 can't represent.
    ignored_payments: Vec<i64>,
    notes: Vec<NoteRow>,
    cards: Vec<CardRow>,
    /// Cards whose password the v1 key can't read.
    unreadable_cards: Vec<i64>,
    /// By table, the rows that lacked a creation or update date in v1.
    filled_dates: Vec<(&'static str, Vec<i64>)>,
    totals: Totals,
}

impl Source {
    async fn read(v1_key: Option<&str>) -> laravel::Result<Self> {
        let connection =
            db::connection("v1").map_err(|_| Error::msg("Set V1_DATABASE_URL to the v1 database before importing."))?;
        let mut v1 = connection.begin().await?;
        db::query!(v1, "SET TRANSACTION READ ONLY").statement().await?;

        let mut source = Self {
            users: db::query!(
                v1,
                "SELECT id, name, email, email_verified_at, password, created_at, updated_at
                 FROM users ORDER BY id"
            )
            .select_as()
            .await?,
            accounts: db::query!(
                v1,
                "SELECT id, name, deleted_at, created_at, updated_at FROM payable_accounts ORDER BY id"
            )
            .select_as()
            .await?,
            payments: db::query!(
                v1,
                "SELECT id, payable_account_id, payer_id, amount, period, created_at, updated_at
                 FROM payable_account_payments WHERE deleted_at IS NULL ORDER BY id"
            )
            .select_as()
            .await?,
            ignored_payments: db::query!(
                v1,
                "SELECT id FROM payable_account_payments WHERE deleted_at IS NOT NULL ORDER BY id"
            )
            .select_as()
            .await?,
            notes: db::query!(
                v1,
                "SELECT id, payable_account_id, user_id, text, amount, date, deleted_at, created_at, updated_at
                 FROM payable_account_notes ORDER BY id"
            )
            .select_as()
            .await?,
            cards: db::query!(
                v1,
                "SELECT id, name, description, username, password, card_number, cpf, created_at, updated_at
                 FROM transport_cards ORDER BY id"
            )
            .select_as()
            .await?,
            unreadable_cards: Vec::new(),
            filled_dates: Vec::new(),
            totals: Totals::of(&mut v1, "deleted_at IS NULL").await?,
        };
        v1.rollback().await?;
        source.encrypt_passwords_again(v1_key)?;
        source.fill_dates(laravel::now().timestamp());

        Ok(source)
    }

    /// Without a usable v1 key, no card is readable.
    fn encrypt_passwords_again(&mut self, v1_key: Option<&str>) -> laravel::Result<()> {
        let v1_key = v1_key.and_then(|key| Encrypter::new(key, Cipher::Aes256Cbc).ok());

        for card in &mut self.cards {
            match v1_key.as_ref().and_then(|key| read_password(key, &card.password)) {
                Some(password) => card.password = crypt::encrypt_string(&password)?,
                None => self.unreadable_cards.push(card.id),
            }
        }

        Ok(())
    }

    /// V2 can't read a row without these dates, which v1's seeder left out.
    fn fill_dates(&mut self, now: Timestamp) {
        self.filled_dates = vec![
            (
                "users",
                fill_dates(&mut self.users, now, |row| {
                    (row.id, &mut row.created_at, &mut row.updated_at)
                }),
            ),
            (
                "payable_accounts",
                fill_dates(&mut self.accounts, now, |row| {
                    (row.id, &mut row.created_at, &mut row.updated_at)
                }),
            ),
            (
                "payable_account_payments",
                fill_dates(&mut self.payments, now, |row| {
                    (row.id, &mut row.created_at, &mut row.updated_at)
                }),
            ),
            (
                "payable_account_notes",
                fill_dates(&mut self.notes, now, |row| {
                    (row.id, &mut row.created_at, &mut row.updated_at)
                }),
            ),
            (
                "transport_cards",
                fill_dates(&mut self.cards, now, |row| {
                    (row.id, &mut row.created_at, &mut row.updated_at)
                }),
            ),
        ];
    }

    /// Warn about what is imported differently from what the operator may expect.
    fn report(&self, console: &mut Console) {
        if !self.ignored_payments.is_empty() {
            console.warn(format!(
                "Ignored payments deleted in v1: {}.",
                join(&self.ignored_payments)
            ));
        }

        for (table, ids) in &self.filled_dates {
            if !ids.is_empty() {
                console.warn(format!(
                    "Rows of {table} without a creation or update date in v1, which was filled in: {}.",
                    join(ids)
                ));
            }
        }

        for card in &self.cards {
            if !is_digits(&card.card_number) || !is_digits(&card.cpf) {
                console.warn(format!(
                    "Transport card {} has a number or CPF with characters that aren't digits, to correct when it's \
                     next edited.",
                    card.id
                ));
            }
        }
    }

    /// Stop at data that v2 can't hold, naming every row to fix.
    fn check(&self) -> laravel::Result<()> {
        let mut problems = Vec::new();
        let mut problem = |ids: Vec<i64>, what: &str| {
            if !ids.is_empty() {
                problems.push(format!("{what}: {}.", join(&ids)));
            }
        };

        problem(
            self.payments
                .iter()
                .filter(|payment| payment.period.day() != 1)
                .map(|payment| payment.id)
                .collect(),
            "Payments with a period that isn't the first day of a month",
        );
        problem(
            self.notes
                .iter()
                .filter(|note| is_longer(&note.text, NOTE_TEXT_LIMIT))
                .map(|note| note.id)
                .collect(),
            &format!("Notes with more than {NOTE_TEXT_LIMIT} characters"),
        );
        problem(
            self.unreadable_cards.clone(),
            "Transport cards whose password can't be read with the key in APP_KEY_V1",
        );
        problem(
            self.cards
                .iter()
                .filter(|card| {
                    is_longer(&card.name, CARD_NAME_LIMIT)
                        || is_longer(card.description.as_deref().unwrap_or_default(), CARD_DESCRIPTION_LIMIT)
                        || is_longer(&card.card_number, CARD_NUMBER_LIMIT)
                        || is_longer(&card.cpf, CARD_CPF_LIMIT)
                })
                .map(|card| card.id)
                .collect(),
            &format!(
                "Transport cards over a limit (name {CARD_NAME_LIMIT}, description {CARD_DESCRIPTION_LIMIT}, \
                 number {CARD_NUMBER_LIMIT}, CPF {CARD_CPF_LIMIT} characters)"
            ),
        );

        if problems.is_empty() {
            return Ok(());
        }

        problems.push("Nothing was imported.".into());
        Err(Error::msg(problems.join("\n")))
    }

    /// Raw inserts keep the ids, dates and password hashes, which the models would fill in.
    async fn write(&self, tx: &mut Transaction<'_>) -> laravel::Result<()> {
        for rows in self.users.chunks(ROWS_PER_INSERT) {
            db::query!(
                tx,
                "INSERT INTO users (id, name, email, email_verified_at, password, created_at, updated_at)
                 VALUES {...rows(id, name, email, email_verified_at, password, created_at, updated_at)}"
            )
            .insert()
            .await?;
        }

        for rows in self.accounts.chunks(ROWS_PER_INSERT) {
            db::query!(
                tx,
                "INSERT INTO payable_accounts (id, name, deleted_at, created_at, updated_at)
                 VALUES {...rows(id, name, deleted_at, created_at, updated_at)}"
            )
            .insert()
            .await?;
        }

        for rows in self.payments.chunks(ROWS_PER_INSERT) {
            db::query!(
                tx,
                "INSERT INTO payable_account_payments
                     (id, payable_account_id, payer_id, amount, period, created_at, updated_at)
                 VALUES {...rows(id, payable_account_id, payer_id, amount, period, created_at, updated_at)}"
            )
            .insert()
            .await?;
        }

        for rows in self.notes.chunks(ROWS_PER_INSERT) {
            db::query!(
                tx,
                "INSERT INTO payable_account_notes
                     (id, payable_account_id, user_id, text, amount, date, deleted_at, created_at, updated_at)
                 VALUES {...rows(
                     id, payable_account_id, user_id, text, amount, date, deleted_at, created_at, updated_at
                 )}"
            )
            .insert()
            .await?;
        }

        for rows in self.cards.chunks(ROWS_PER_INSERT) {
            db::query!(
                tx,
                "INSERT INTO transport_cards
                     (id, name, description, username, password, card_number, cpf, created_at, updated_at)
                 VALUES {...rows(
                     id, name, description, username, password, card_number, cpf, created_at, updated_at
                 )}"
            )
            .insert()
            .await?;
        }

        Ok(())
    }

    fn ignored(&self, table: &str) -> usize {
        match table {
            "payable_account_payments" => self.ignored_payments.len(),
            _ => 0,
        }
    }
}

fn is_digits(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_longer(text: &str, limit: usize) -> bool {
    text.chars().count() > limit
}

/// Give each row that lacks a date its other one, or `now` without either, and return the ids of those rows.
/// `dates` gives a row's id and both dates.
fn fill_dates<T>(
    rows: &mut [T],
    now: Timestamp,
    dates: impl Fn(&mut T) -> (i64, &mut Option<Timestamp>, &mut Option<Timestamp>),
) -> Vec<i64> {
    let mut filled = Vec::new();

    for row in rows {
        let (id, created_at, updated_at) = dates(row);
        if created_at.is_some() && updated_at.is_some() {
            continue;
        }

        let date = created_at.or(*updated_at).unwrap_or(now);
        created_at.get_or_insert(date);
        updated_at.get_or_insert(date);
        filled.push(id);
    }

    filled
}

/// What the summary compares, computed by each database.
struct Totals {
    rows: BTreeMap<&'static str, usize>,
    /// The sum of the payments by month, as `YYYY-MM`.
    months: BTreeMap<String, Decimal>,
}

#[derive(db::FromRow)]
struct MonthRow {
    month: String,
    total: Decimal,
}

impl Totals {
    /// `payments` is the SQL condition for the payments that count towards the months.
    async fn of(tx: &mut Transaction<'_>, payments: &'static str) -> laravel::Result<Self> {
        let mut rows = BTreeMap::new();
        for table in TABLES {
            rows.insert(table, count(tx, table).await?);
        }

        let months = tx
            .query(AssertSqlSafe(format!(
                "SELECT to_char(period, 'YYYY-MM') AS month, SUM(amount) AS total
                 FROM payable_account_payments WHERE {payments} GROUP BY 1"
            )))
            .select_as::<MonthRow>()
            .await?
            .into_iter()
            .map(|row| (row.month, row.total))
            .collect();

        Ok(Self { rows, months })
    }
}

/// Print both sides and tell whether they match.
fn compare(source: &Source, imported: &Totals, console: &mut Console) -> bool {
    let mut matches = true;

    console.table(
        ["Table", "v1", "Ignored", "v2"],
        TABLES.map(|table| {
            let (before, ignored, after) = (source.totals.rows[table], source.ignored(table), imported.rows[table]);
            matches &= before == ignored + after;

            [
                table.to_owned(),
                before.to_string(),
                ignored.to_string(),
                after.to_string(),
            ]
        }),
    );

    let (before, after) = (&source.totals.months, &imported.months);
    matches &= before == after;

    let months: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    let total = |totals: &BTreeMap<String, Decimal>, month| totals.get(month).map_or("-".into(), Decimal::to_string);
    console.table(
        ["Month", "Payments in v1", "Payments in v2"],
        months
            .into_iter()
            .map(|month| [month.clone(), total(before, month), total(after, month)]),
    );

    matches
}

async fn refuse_unless_empty(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let mut used = Vec::new();
    for table in TABLES.into_iter().chain([BALANCES_TABLE]) {
        if count(tx, table).await? > 0 {
            used.push(table);
        }
    }

    if used.is_empty() {
        return Ok(());
    }

    Err(Error::msg(format!(
        "The import needs an empty database, but these tables have rows: {}. Nothing was imported.",
        join(&used)
    )))
}

/// Make the next id of each table follow the largest one imported, or start at 1.
async fn advance_sequences(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in TABLES {
        tx.query(AssertSqlSafe(format!(
            "SELECT setval(pg_get_serial_sequence('{table}', 'id'), COALESCE(MAX(id), 1), MAX(id) IS NOT NULL)
             FROM {table}"
        )))
        .select()
        .await?;
    }

    Ok(())
}

async fn count(tx: &mut Transaction<'_>, table: &'static str) -> laravel::Result<usize> {
    let count = tx
        .query(AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    Ok(usize::try_from(count)?)
}

fn join(items: &[impl ToString]) -> String {
    items.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
}

/// The content of a string in PHP's serialized format, `s:<length in bytes>:"<content>";`.
fn unserialize(text: &str) -> Option<&str> {
    let (_, content) = text.strip_prefix("s:")?.split_once(":\"")?;
    let content = content.strip_suffix("\";")?;

    (text == format!("s:{}:\"{content}\";", content.len())).then_some(content)
}

/// The password behind what v1 stored, or `None` when the key can't read it.
fn read_password(v1_key: &Encrypter, stored: &str) -> Option<String> {
    let password = v1_key.decrypt_string(stored).ok()?;

    // A v1 migration serialized the password before encrypting it...
    Some(unserialize(&password).map(str::to_owned).unwrap_or(password))
}
