use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("files", |table| {
            table.id();
            table.morphs("fileable");
            table.string("url");
            table.timestamps();
        })
        .await
}
