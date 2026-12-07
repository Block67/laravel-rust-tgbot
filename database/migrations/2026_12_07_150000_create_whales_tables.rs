use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscribers", |table| {
            table.id();
            table.big_integer("chat_id").unique();
            table.string("username").nullable();
            table.string("first_name").nullable();
            table.big_integer("min_btc").default(100);
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("whale_transactions", |table| {
            table.id();
            table.string("txid").unique();
            table.big_integer("block_height").index();
            table.big_integer("amount_sats");
            table.big_integer("amount_usd");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("scanned_blocks", |table| {
            table.id();
            table.big_integer("height").unique();
            table.timestamps();
        })
        .await
}
