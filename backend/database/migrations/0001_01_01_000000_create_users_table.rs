use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("first_name");
            table.string("last_name").nullable();
            table.string("nickname").nullable().unique();
            table.string("email").unique();
            table.string("password");
            table.string("avatar").nullable();
            table.integer("balance").default(0);
            table.timestamp("email_verified_at").nullable();
            table.string("provider").nullable();
            table.string("provider_id").nullable();
            table.remember_token();
            table.timestamps();

            table.unique(["provider", "provider_id"]);
        })
        .await
}
