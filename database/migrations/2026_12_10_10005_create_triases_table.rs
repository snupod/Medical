use laravel::db::Transaction;

/// Triase IGD: komponen GCS diisi petugas, skor GCS dan kesadarannya dihitung server; tingkat
/// triase wajib didukung tanda vital yang terbaca.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("triases", |table| {
            table.id();
            table.foreign_id("pendaftaran_id").references("pendaftarans").cascade_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            // Komponen GCS; totalnya dihitung server.
            table.tiny_integer("gcs_mata").nullable();
            table.tiny_integer("gcs_verbal").nullable();
            table.tiny_integer("gcs_motorik").nullable();
            table.tiny_integer("gcs").nullable();
            table.string("kesadaran").length(30).nullable();
            // Tanda vital utama sebagai angka.
            table.small_integer("sistolik").nullable();
            table.small_integer("diastolik").nullable();
            table.small_integer("frek_nafas").nullable();
            table.small_integer("frek_nadi").nullable();
            table.decimal("suhu", 4, 1).nullable();
            table.small_integer("saturasi").nullable();
            table.tiny_integer("skala_nyeri").nullable();
            // resusitasi | emergency | urgent | less_urgent | non_urgent | doa
            table.string("tingkat").length(20).nullable();
            table.string("alasan_tingkat").length(500).nullable();
            table.boolean("final").default(false);
            table.integer("dibuat_oleh").nullable();
            table.integer("final_oleh").nullable();
            table.timestamp("final_pada").nullable();
            table.timestamps();

            table.index("pendaftaran_id");
            table.index("tingkat");
        })
        .await
}
