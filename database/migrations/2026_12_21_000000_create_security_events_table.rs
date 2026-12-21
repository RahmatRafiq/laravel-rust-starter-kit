use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("security_events", |table| {
            table.id();
            table.string("event");
            table.string("severity").length(20).default("info");
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table
                .foreign_id("target_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("subject").nullable();
            table.string("ip").length(45).nullable();
            table.text("user_agent").nullable();
            table.jsonb("metadata").default("{}");
            table.timestamp("created_at");

            table.index(["event", "created_at"]);
            table.index(["severity", "created_at"]);
            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("security_event_severities", |table| {
            table.id();
            table.string("event").length(100).unique();
            table.string("severity").length(20);
            table.timestamps();
        })
        .await
}
