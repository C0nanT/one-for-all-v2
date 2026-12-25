use std::collections::{BTreeMap, BTreeSet};

use laravel::Error;
use laravel::console::{Console, command};
use laravel::db::{self, AssertSqlSafe, Transaction};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

/// The imported tables, which have the same names in both databases.
const TABLES: [&str; 4] = [
    "users",
    "payable_accounts",
    "payable_account_payments",
    "payable_account_notes",
];

/// The length of `payable_account_notes.text`, which had no limit in v1.
const NOTE_TEXT_LIMIT: usize = 1000;

/// PostgreSQL takes at most 65,535 parameters in one statement.
const ROWS_PER_INSERT: usize = 1000;

/// Import the v1 data into this empty database, all or nothing.
#[command("v1:import")]
pub async fn import_v1(
    /// Run every check and undo the writes at the end.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let source = Source::read().await?;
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

/// What v1 holds, read in one go.
struct Source {
    users: Vec<UserRow>,
    accounts: Vec<AccountRow>,
    payments: Vec<PaymentRow>,
    /// Payments with a logical deletion, which v2 can't represent.
    ignored_payments: Vec<i64>,
    notes: Vec<NoteRow>,
    totals: Totals,
}

impl Source {
    async fn read() -> laravel::Result<Self> {
        let connection =
            db::connection("v1").map_err(|_| Error::msg("Set V1_DATABASE_URL to the v1 database before importing."))?;
        let mut v1 = connection.begin().await?;
        db::query!(v1, "SET TRANSACTION READ ONLY").statement().await?;

        let source = Self {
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
            totals: Totals::of(&mut v1, "deleted_at IS NULL").await?,
        };
        v1.rollback().await?;

        Ok(source)
    }

    /// Warn about what is imported differently from what the operator may expect.
    fn report(&self, console: &mut Console) {
        for user in &self.users {
            if user.email != user.email.to_lowercase() {
                console.warn(format!(
                    "User {} has capital letters in the e-mail and can't log in until it's changed to lowercase.",
                    user.id
                ));
            }
        }

        if !self.ignored_payments.is_empty() {
            console.warn(format!(
                "Ignored payments deleted in v1: {}.",
                join(&self.ignored_payments)
            ));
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
                .filter(|note| note.text.chars().count() > NOTE_TEXT_LIMIT)
                .map(|note| note.id)
                .collect(),
            &format!("Notes with more than {NOTE_TEXT_LIMIT} characters"),
        );

        // V2 can't read a row without these dates...
        problem(
            undated(
                self.users
                    .iter()
                    .map(|user| (user.id, user.created_at, user.updated_at)),
            ),
            "Users without a creation or update date",
        );
        problem(
            undated(
                self.accounts
                    .iter()
                    .map(|account| (account.id, account.created_at, account.updated_at)),
            ),
            "Accounts without a creation or update date",
        );
        problem(
            undated(
                self.payments
                    .iter()
                    .map(|payment| (payment.id, payment.created_at, payment.updated_at)),
            ),
            "Payments without a creation or update date",
        );
        problem(
            undated(
                self.notes
                    .iter()
                    .map(|note| (note.id, note.created_at, note.updated_at)),
            ),
            "Notes without a creation or update date",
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

        Ok(())
    }

    fn ignored(&self, table: &str) -> usize {
        match table {
            "payable_account_payments" => self.ignored_payments.len(),
            _ => 0,
        }
    }
}

/// The ids of the rows, given with their creation and update dates, that lack one of the dates.
fn undated(rows: impl Iterator<Item = (i64, Option<Timestamp>, Option<Timestamp>)>) -> Vec<i64> {
    rows.filter(|(_, created_at, updated_at)| created_at.is_none() || updated_at.is_none())
        .map(|(id, ..)| id)
        .collect()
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
    for table in TABLES {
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
