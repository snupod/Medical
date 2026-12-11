use laravel::db::Transaction;

/// Item pengeluaran barang beserta batchnya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pengeluaran_barang_items", |table| {
            table.id();
            table.string("user_input").nullable();
            table.integer("pengeluaran_id");
            table.string("kode_obat_alkes").length(100);
            table.string("nama_obat_alkes");
            table.string("batch").length(100).nullable();
            table.integer("qty");
            table.timestamps();
            table.index("pengeluaran_id");
        })
        .await
}
