use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("routers", |table| {
            table.id();
            table.string("ip_address").length(64).unique();
            table.string("name").length(120);
            table.string("zabbix_host").length(120).nullable();
            table.boolean("is_active").default(true);
            table.text("notes").nullable();
            table.timestamps();
        })
        .await
}
