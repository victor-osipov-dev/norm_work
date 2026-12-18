use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("contact_messages", |table| {
            table.id();
            table.string("name");
            table.string("email");
            table.integer("user_id").default(0);
            table.string("target_type").default("support").index();
            table.integer("target_id").default(0);
            table.text("message");
            table.timestamps();
        })
        .await
}
