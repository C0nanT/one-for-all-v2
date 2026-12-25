use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("transport_card_balances", |table| {
            table.id();
            table.foreign_id("transport_card_id").constrained().cascade_on_delete();
            table.date("day");
            table.decimal("balance", 10, 2);
            table.text("card_number");
            table.text("last_used_at").nullable();
            table.text("holder_name").nullable();
            table.timestamp("fetched_at");
            table.timestamps();
            table.unique(["transport_card_id", "day"]);
        })
        .await
}
