use laravel::db::Transaction;

/// Domain obstetri: pemeriksaan kehamilan, persalinan, dan kelahiran bayi. Kelahiran adalah
/// sumber data RL 4b.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("obstetri_pemeriksaans", |table| {
            table.id();
            table.foreign_id("pendaftaran_id").references("pendaftarans").cascade_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.tiny_integer("usia_gestasi_minggu").nullable();
            table.string("metode_rencana_lahir").length(30).nullable();
            table.tiny_integer("gravidah").nullable();
            table.tiny_integer("paritas").nullable();
            table.small_integer("detak_jantung_janin").nullable();
            table.string("posisi_janin").length(30).nullable();
            table.text("catatan").nullable();
            table.integer("oleh").nullable();
            table.timestamps();

            table.index("pendaftaran_id");
        })
        .await?;

    tx.schema()
        .create("persalinans", |table| {
            table.id();
            table.foreign_id("pendaftaran_id").references("pendaftarans").cascade_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            // spontan | forseps | vacuum | sectio_caesarea
            table.string("cara").length(30);
            table.timestamp("tanggal_persalinan");
            table.tiny_integer("umur_gestasi_minggu").nullable();
            table.string("penyulit_maternal").length(191).nullable();
            table.string("penyulit_neonatal").length(191).nullable();
            table.integer("oleh").nullable();
            table.timestamps();

            table.index("pendaftaran_id");
            // RL 4b membaca rentang tanggal persalinan.
            table.index("tanggal_persalinan");
        })
        .await?;

    tx.schema()
        .create("kelahirans", |table| {
            table.id();
            table.foreign_id("persalinan_id").references("persalinans").cascade_on_delete();
            table.string("nama_bayi").length(191);
            // L | P
            table.string("jenis_kelamin").length(1);
            table.small_integer("panjang_cm").nullable();
            table.integer("berat_gram").nullable();
            table.string("astat_bayi").length(10).nullable();
            table.string("nama_ayah").length(191).nullable();
            table.string("nama_ibu").length(191).nullable();
            table.timestamps();

            table.index("persalinan_id");
        })
        .await
}
