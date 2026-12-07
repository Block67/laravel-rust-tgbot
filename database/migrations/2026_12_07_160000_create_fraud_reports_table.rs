use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reports", |table| {
            table.id();
            table.string("target");
            table.string("value");
            table.string("category");
            table.text("description");
            table.text("evidence").nullable();
            table.string("contact").nullable();
            table.string("status").default("pending").index();
            table.timestamp("reviewed_at").nullable();
            table.timestamps();
            table.index(["target", "value"]);
        })
        .await
}
