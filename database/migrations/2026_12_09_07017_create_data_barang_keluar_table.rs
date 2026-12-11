use laravel::db::Transaction;

/// Buku barang keluar gudang utama per permintaan yang diproses.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("data_barang_keluar", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_request");
            table.string("nama_klinik");
            table.string("tanggal_request");
            table.string("kode_obat_alkes");
            table.string("nama_obat_alkes");
            table.string("harga_dasar");
            table.integer("qty");
            table.string("tanggal_terima_obat");
            table.timestamp("expired").nullable();
            table.timestamps();
            table.index("kode_request");
        })
        .await
}
