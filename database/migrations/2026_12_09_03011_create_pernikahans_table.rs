use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pernikahans", |table| {
            table.id();
            table.string("nama");
            table.timestamps();
        })
        .await
}
