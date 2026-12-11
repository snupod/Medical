use laravel::db::Transaction;

/// Barang yang sudah disiapkan gudang utama, menunggu diterima klinik.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permintaan_barang_konfirmasi", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_request");
            table.string("nama_klinik");
            table.string("tanggal_request");
            table.string("kode_obat_alkes");
            table.string("nama_obat_alkes");
            table.string("harga_dasar");
            table.integer("qty");
            table.string("jenis_barang").nullable();
            table.string("tanggal_terima_obat");
            table.timestamp("expired").nullable();
            table.timestamps();
            table.index("kode_request");
        })
        .await
}
