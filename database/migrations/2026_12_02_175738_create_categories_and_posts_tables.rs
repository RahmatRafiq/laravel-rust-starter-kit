use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").nullable().constrained().null_on_delete();
            table.string("title");
            table.text("body");
            table.boolean("published").default(false);
            table.timestamps();
            table.soft_deletes();

            table.index(["deleted_at", "created_at"]);
        })
        .await
}
