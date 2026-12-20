use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("security_events", |table| {
            table.string("severity").length(20).default("info");
            table.index(["severity", "created_at"]);
        })
        .await?;

    tx.query(
        "UPDATE security_events SET severity = CASE event \
         WHEN 'role.permissions_changed' THEN 'critical' \
         WHEN 'authz.denied' THEN 'high' \
         WHEN 'auth.rate_limited' THEN 'high' \
         WHEN 'export.denied' THEN 'high' \
         WHEN 'security.severity_changed' THEN 'high' \
         WHEN 'auth.login_failed' THEN 'warning' \
         WHEN 'role.assigned' THEN 'warning' \
         WHEN 'user.deleted' THEN 'warning' \
         WHEN 'impersonation.started' THEN 'warning' \
         ELSE 'info' \
         END",
    )
    .statement()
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
