use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("transport_cards", |table| {
            table.id();
            table.string("name").length(80);
            table.string("description").length(500).nullable();
            table.string("username");
            table.text("password");
            table.string("card_number").length(50);
            table.string("cpf").length(14);
            table.timestamps();
        })
        .await
}
