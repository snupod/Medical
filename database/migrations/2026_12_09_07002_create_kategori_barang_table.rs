use laravel::db::Transaction;

/// Kategori barang gudang.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kategori_barang", |table| {
            table.id();
            table.string("nama");
            table.timestamps();
        })
        .await
}
