use laravel::db::Transaction;

/// Stok barang gudang utama per batch kedatangan.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stok_barangs", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_obat_alkes");
            table.string("nama_obat_alkes");
            table.integer("qty");
            table.string("tanggal_terima_obat");
            table.string("expired");
            table.string("nomor_seri").length(100).nullable();
            table.timestamps();
            table.index("kode_obat_alkes");
            table.index("nomor_seri");
        })
        .await
}
