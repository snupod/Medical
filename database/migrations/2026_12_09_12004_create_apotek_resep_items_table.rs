use laravel::db::Transaction;

/// Baris item resep. Kode barang wajib karena seluruh aturan keselamatan memetakan lewat kode.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apotek_resep_items", |table| {
            table.id();
            table
                .foreign_id("apotek_resep_id")
                .references("apotek_reseps")
                .cascade_on_delete();
            table.string("kode_barang").length(100);
            table.string("nama_barang").length(191);
            table.decimal("qty", 12, 4);
            table.string("satuan").length(30).nullable();
            table.integer("ruang_id").nullable();
            table.string("asal_resep").length(20).nullable();
            table.decimal("sisa_layanan_qty", 12, 4).nullable();
            table.text("instruksi").nullable();
            table.string("signa").length(191).nullable();
            table.timestamps();

            table.index(["kode_barang"]);
            table.index(["ruang_id"]);
        })
        .await
}
