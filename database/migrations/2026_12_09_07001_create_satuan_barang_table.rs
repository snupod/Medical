use laravel::db::Transaction;

/// Satuan barang gudang.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("satuan_barang", |table| {
            table.id();
            table.string("nama").nullable();
            table.timestamps();
        })
        .await
}
