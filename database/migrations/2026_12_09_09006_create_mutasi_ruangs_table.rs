use laravel::db::Transaction;

/// Perpindahan kamar; nama kamar disimpan teks agar tetap tercatat walau master kamar berubah.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("mutasi_ruangs", |table| {
            table.id();
            table.foreign_id("pendaftaran_id").nullable().references("pendaftarans").null_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.foreign_id("kamar_asal_id").nullable().references("rawat_inap_kamars").null_on_delete();
            table.foreign_id("kamar_tujuan_id").nullable().references("rawat_inap_kamars").null_on_delete();
            table.string("kamar_asal").length(60).nullable();
            table.string("kamar_tujuan").length(60);
            table.string("kelas_asal").length(10).nullable();
            table.string("kelas_tujuan").length(10).nullable();
            table.date("tanggal");
            table.string("alasan").length(255).nullable();
            table.integer("dibuat_oleh").nullable();
            table.timestamps();

            table.index("pendaftaran_id");
            table.index("pasien_id");
            table.index("tanggal");
        })
        .await
}
