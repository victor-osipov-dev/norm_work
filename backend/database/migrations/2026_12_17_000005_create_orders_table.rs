use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.string("title");
            table.text("description");
            table.string("category").default("programming").index();
            table.integer("min_price");
            table.integer("max_price");
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.integer("number_feedbacks").default(0);
            table.boolean("is_viewed").default(false);
            table.timestamps();
        })
        .await
}
