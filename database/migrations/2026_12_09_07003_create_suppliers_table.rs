use laravel::db::Transaction;

/// Supplier barang.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("suppliers", |table| {
            table.id();
            table.string("kode");
            table.string("nama");
            table.string("nama_pic");
            table.string("telepon_pic");
            table.timestamps();
        })
        .await
}
