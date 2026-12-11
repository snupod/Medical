use laravel::db::Transaction;

/// Skala penilaian satu tabel (Morse dulu): komponen JSON, skor dihitung server. Satu baris per
/// kunjungan per jenis skala.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_penilaians", |table| {
            table.id();
            table.foreign_id("pendaftaran_id").references("pendaftarans").cascade_on_delete();
            // morse | barthel | dekubitus | dst. (nama skala terdaftar).
            table.string("jenis_skala").length(40);
            // Jawaban per komponen: {nama_komponen: nilai}.
            table.json("komponen");
            // Dihitung server; `None` berarti skala belum punya aturan skor otomatis.
            table.integer("skor").nullable();
            table.text("kesimpulan").nullable();
            table.integer("dibuat_oleh").nullable();
            table.timestamps();

            table.unique(["pendaftaran_id", "jenis_skala"]).name("penilaian_kunjungan_jenis_uq");
            table.index("pendaftaran_id");
        })
        .await
}
