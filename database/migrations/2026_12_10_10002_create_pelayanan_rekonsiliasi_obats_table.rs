use laravel::db::Transaction;

/// Rekonsiliasi obat tiga titik: admisi, discharge, transfer. Satu baris per kunjungan per
/// titik; daftar obatnya JSON dan skor kelengkapannya dihitung saat dibaca.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_rekonsiliasi_obats", |table| {
            table.id();
            table.foreign_id("pendaftaran_id").references("pendaftarans").cascade_on_delete();
            // admisi | discharge | transfer
            table.string("titik").length(20);
            // Larik obat {name, dosis, rute, frekuensi, berlanjut}.
            table.json("daftar");
            table.text("catatan").nullable();
            table.integer("dibuat_oleh").nullable();
            table.timestamps();

            table.unique(["pendaftaran_id", "titik"]).name("rekonsiliasi_titik_uq");
            table.index("pendaftaran_id");
        })
        .await
}
