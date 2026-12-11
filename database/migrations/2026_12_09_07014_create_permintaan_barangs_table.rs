use laravel::db::Transaction;

/// Permintaan barang dari klinik ke gudang; statusnya: 0 baru, 1 dikonfirmasi,
/// 2 diproses, 3 diterima, 4 ditolak.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permintaan_barangs", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_request");
            table.string("kode_klinik");
            table.string("nama_klinik");
            table.string("status");
            table.string("tanggal_input");
            table.timestamps();
            table.index("kode_request");
            table.index("kode_klinik");
        })
        .await
}
