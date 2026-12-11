use laravel::db::Transaction;

/// Riwayat pendidikan dokter, tercatat saat verifikasi dokter.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dokter_pendidikans", |table| {
            table.id();
            table.big_integer("dokter_id").unsigned().index();
            table.string("jenjang");
            table.string("institusi").nullable();
            table.string("tahun_lulus").nullable();
            table.string("nomor_ijazah").nullable();
            // Nama berkas pada disk `sdm`, subjalur `dokter/ijazah/`.
            table.string("file_ijazah").nullable();
            table.timestamps();
        })
        .await
}
