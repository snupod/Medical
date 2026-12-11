use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("set_sehats", |table| {
            table.id();
            table.string("org_id");
            table.string("client_id");
            table.string("client_secret");
            table.timestamps();
        })
        .await
}
