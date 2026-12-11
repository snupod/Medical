use laravel::db::Transaction;

/// Riwayat pelatihan perawat, tercatat saat verifikasi perawat.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("perawat_pelatihans", |table| {
            table.id();
            table.big_integer("perawat_id").unsigned().index();
            table.string("nama_pelatihan");
            table.string("penyelenggara").nullable();
            table.date("tanggal_mulai").nullable();
            table.date("tanggal_selesai").nullable();
            table.string("nomor_sertifikat").nullable();
            // Nama berkas pada disk `sdm`, subjalur `perawat/sertifikat/`.
            table.string("file_sertifikat").nullable();
            table.timestamps();
        })
        .await
}
