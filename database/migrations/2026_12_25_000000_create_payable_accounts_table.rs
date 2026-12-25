use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payable_accounts", |table| {
            table.id();
            table.string("name").length(80);
            table.soft_deletes();
            table.timestamps();
        })
        .await
}
