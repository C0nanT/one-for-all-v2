use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payable_account_notes", |table| {
            table.id();
            table.foreign_id("payable_account_id").constrained().restrict_on_delete();
            table.foreign_id("user_id").constrained().restrict_on_delete();
            table.string("text").length(1000);
            table.decimal("amount", 15, 2);
            table.date("date");
            table.soft_deletes();
            table.timestamps();
            table.index("date");
        })
        .await
}
