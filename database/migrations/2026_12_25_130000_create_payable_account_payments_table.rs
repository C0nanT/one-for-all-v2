use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payable_account_payments", |table| {
            table.id();
            table.foreign_id("payable_account_id").constrained().restrict_on_delete();
            table.foreign_id("payer_id").nullable().references("users").restrict_on_delete();
            table.decimal("amount", 15, 2);
            table.date("period");
            table.timestamps();
            table.unique(["payable_account_id", "period"]);
            table.index("period");
        })
        .await
}
