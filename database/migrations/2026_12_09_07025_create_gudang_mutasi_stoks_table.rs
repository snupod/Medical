use laravel::db::Transaction;

/// Ledger mutasi stok domain gudang yang tidak dapat diubah: masuk, keluar, penyesuaian.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gudang_mutasi_stoks", |table| {
            table.id();
            table
                .foreign_id("gudang_stok_id")
                .references("gudang_stoks")
                .cascade_on_delete();
            table
                .foreign_id("gudang_barang_id")
                .references("gudang_barangs")
                .cascade_on_delete();
            table.string("tipe").length(20);
            table.decimal("qty", 14, 2);
            table.decimal("qty_sebelum", 14, 2);
            table.decimal("qty_sesudah", 14, 2);
            table.string("referensi_tipe").length(50).nullable();
            table.foreign_id("referensi_id").nullable();
            table.text("catatan").nullable();
            table.foreign_id("user_input").nullable();
            table.foreign_id("dibalik_oleh").nullable();
            table.timestamps();
            table.index("gudang_barang_id");
            table.index("gudang_stok_id");
        })
        .await
}
