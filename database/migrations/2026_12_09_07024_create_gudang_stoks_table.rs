use laravel::db::Transaction;

/// Stok domain gudang per ruang dan batch.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gudang_stoks", |table| {
            table.id();
            table
                .foreign_id("gudang_barang_id")
                .references("gudang_barangs")
                .cascade_on_delete();
            table.string("ruang").length(60).nullable();
            table.string("batch").length(50).nullable();
            table.date("masa_berlaku").nullable();
            table.decimal("stok", 14, 2).default(0.0);
            table.foreign_id("terverifikasi_oleh").nullable();
            table.timestamps();
            table.index(["gudang_barang_id", "ruang"]);
            table.index("masa_berlaku");
        })
        .await
}
