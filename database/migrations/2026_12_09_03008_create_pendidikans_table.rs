use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pendidikans", |table| {
            table.id();
            table.string("nama");
            table.string("singkatan").nullable();
            table.string("level").nullable();
            table.timestamps();
        })
        .await
}
