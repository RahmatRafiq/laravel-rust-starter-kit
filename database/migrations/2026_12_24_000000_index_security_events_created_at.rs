use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("security_events", |table| {
            table.index(["created_at"]);
        })
        .await
}
