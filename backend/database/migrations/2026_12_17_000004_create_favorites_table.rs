use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("favorites", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["user_id", "post_id"]);
        })
        .await
}
