use laravel::db::Transaction;

/// Master jenis radiologi: satu nama per jenis pemeriksaan.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("radiologi_jenis", |table| {
            table.id();
            table.string("nama").length(255);
            table.timestamps();
        })
        .await
}
