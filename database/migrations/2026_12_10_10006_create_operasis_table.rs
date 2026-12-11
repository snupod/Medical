use laravel::db::Transaction;

/// Operasi bedah: status ditegakkan (dijadwalkan → dalam_proses → selesai/batal), durasi dihitung
/// server, implan wajib nomor serinya. Sumber data RL 4a.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("operasis", |table| {
            table.id();
            table.foreign_id("pendaftaran_id").references("pendaftarans").cascade_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            // Tim bedah.
            table.foreign_id("operator").nullable().references("dokters").null_on_delete();
            table.foreign_id("asisten_operator").nullable().references("dokters").null_on_delete();
            table.foreign_id("operator_anastesi").nullable().references("dokters").null_on_delete();
            table.string("jenis_operasi").length(50).nullable();
            // elective | emergency | cito
            table.string("golongan_operasi").length(20).nullable();
            table.string("nama_operasi").length(200);
            table.timestamp("tanggal_mulai");
            table.timestamp("tanggal_selesai").nullable();
            // Dihitung server dari selisih mulai dan selesai.
            table.integer("durasi_menit").nullable();
            table.text("pre_bedah").nullable();
            table.text("pasca_bedah").nullable();
            table.text("laporan_operasi").nullable();
            table.text("alasan_pembatalan").nullable();
            table.text("komplikasi").nullable();
            // Implan yang tertanam beserta nomor serinya.
            table.boolean("menggunakan_implan").default(false);
            table.string("jenis_implan").length(100).nullable();
            table.string("nama_implan").length(191).nullable();
            table.string("no_seri_implan").length(100).nullable();
            table.tiny_integer("perdarahan").nullable();
            // dijadwalkan | dalam_proses | selesai | batal
            table.string("status").length(30).default("dijadwalkan");
            table.integer("dibuat_oleh").nullable();
            table.integer("diverifikasi_oleh").nullable();
            table.timestamp("diverifikasi_pada").nullable();
            table.timestamps();

            table.index("status");
            table.index("pendaftaran_id");
            // RL 4a membaca rentang tanggal operasi.
            table.index("tanggal_mulai");
        })
        .await
}
