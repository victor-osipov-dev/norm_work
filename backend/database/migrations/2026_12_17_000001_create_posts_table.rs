use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.string("title");
            table.text("description");
            table.string("type").index();
            table.integer("min_price");
            table.integer("max_price");
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamps();
        })
        .await
}
