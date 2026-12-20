use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("syslog_events", |table| {
            table.id();
            table.string("router_ip").length(64).index();
            table.string("router_name").length(120).index();
            table.string("kind").length(32).index();
            table.string("severity").length(24).default("info");
            table.string("topic").length(64).default("system,info");
            table.string("actor").length(120).nullable();
            table.string("actor_ip").length(64).nullable();
            table.string("actor_proto").length(32).nullable();
            table.string("title").length(255);
            table.string("command_head").length(255).nullable();
            table.string("menu").length(120).nullable();
            table.string("action").length(32).nullable();
            table.text("impact").nullable();
            table.text("affects").nullable();
            table.json("changed_json").nullable();
            table.json("params_json").nullable();
            table.text("raw_body");
            table.text("whatsapp_message").nullable();
            table.timestamp("occurred_at").index();
            table.timestamps();
        })
        .await
}
