use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.string("key").length(120).primary();
            table.text("value").nullable();
            table.timestamps();
        })
        .await
}
