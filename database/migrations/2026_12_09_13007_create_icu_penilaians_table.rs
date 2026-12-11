use laravel::db::Transaction;

/// Penilaian ICU pada ruang intensif master; kategori ringan/sedang/berat dihitung server.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("icu_penilaians", |table| {
            table.id();
            table
                .foreign_id("layanan_id")
                .nullable()
                .references("layanan_khususes")
                .null_on_delete();
            table.integer("pasien_id").index();
            table.string("nama_pasien").length(191).nullable();
            table.string("no_rm").length(30).nullable();
            table.date("tanggal");
            table.boolean("ventilator").default(false);
            table.integer("skor");
            table.string("kategori").length(20);
            table.text("catatan").nullable();
            table.timestamps();

            table.index(["layanan_id", "tanggal"]);
        })
        .await
}
