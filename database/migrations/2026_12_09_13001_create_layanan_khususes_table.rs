use laravel::db::Transaction;

/// Master ruang layanan khusus (ICU/HCU/NICU/HD). `ruang_id` merujuk ruang rawat inap seperti
/// pola `tambah_ruang_*` aplikasi lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("layanan_khususes", |table| {
            table.id();
            table
                .foreign_id("ruang_id")
                .nullable()
                .references("rawat_inap_ruangans")
                .null_on_delete();
            table.string("jenis").length(10);
            table.string("nama_ruang").length(100);
            table.integer("kapasitas").default(0);
            table.integer("terisi").default(0);
            table.boolean("aktif").default(true);
            table.timestamps();

            table.unique(["jenis", "nama_ruang"]);
        })
        .await
}
