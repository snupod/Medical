use laravel::db::Transaction;

/// Riwayat pendidikan perawat, tercatat saat verifikasi perawat.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("perawat_pendidikans", |table| {
            table.id();
            table.big_integer("perawat_id").unsigned().index();
            table.string("jenjang");
            table.string("institusi").nullable();
            table.string("tahun_lulus").nullable();
            table.string("nomor_ijazah").nullable();
            // Nama berkas pada disk `sdm`, subjalur `perawat/ijazah/`.
            table.string("file_ijazah").nullable();
            table.timestamps();
        })
        .await
}
