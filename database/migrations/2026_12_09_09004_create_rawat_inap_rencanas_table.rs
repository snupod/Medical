use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rawat_inap_rencanas", |table| {
            table.id();
            table
                .foreign_id("pendaftaran_id")
                .references("pendaftarans")
                .cascade_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.foreign_id("dokter_id").nullable().references("dokters").null_on_delete();
            table.string("jenis_ruang").length(30).nullable();
            table.date("tanggal");
            table.text("indikasi");
            // proses | selesai | batal
            table.string("status").length(20).default("proses");
            table.integer("dibuat_oleh").nullable();
            table.timestamps();

            table.index("status");
        })
        .await
}
