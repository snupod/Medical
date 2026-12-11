use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pekerjaans", |table| {
            table.id();
            table.string("nama");
            table.timestamps();
        })
        .await
}
