use laravel::db::Transaction;

/// Penimbangan balita posyandu; status gizinya dihitung server terhadap acuan median.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gizi_penimbangans", |table| {
            table.id();
            table.foreign_id("pasien_id").nullable().constrained().null_on_delete();
            // Snapshot nama dan nomor rekam medis pasien; tetap terisi server.
            table.string("nama_pasien").length(150).nullable();
            table.string("no_rm").length(30).nullable();
            table.date("tanggal");
            table.integer("umur_bulan");
            table.string("jk").length(10);
            table.float("bb");
            table.float("tb").nullable();
            table.string("status_bb_u").length(20).nullable();
            table.string("status_tb_u").length(20).nullable();
            table.string("status_bb_tb").length(20).nullable();
            table.string("petugas").length(100).nullable();
            table.foreign_id("petugas_id").nullable().references("staff").null_on_delete();
            table.timestamps();

            table.index("pasien_id").name("gizi_penimbangans_pasien_idx");
            table.index(["pasien_id", "tanggal"]).name("gizi_penimbangans_pasien_tanggal_idx");
        })
        .await
}
