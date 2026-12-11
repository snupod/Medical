use laravel::db::Transaction;

/// Berkas klaim JKN bulanan: himpunan klaim satu periode dengan status pengirimannya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("berkas_klaims", |table| {
            table.id();
            table.small_integer("tahun").unsigned();
            table.integer("bulan").unsigned();
            table.integer("jenis_pelayanan").unsigned();
            table.string("status").length(20).default("terbuka");
            table.integer("jumlah_sep").unsigned().default(0);
            table.foreign_id("dikirim_oleh").nullable().references("users").null_on_delete();
            table.timestamp("dikirim_pada").nullable();
            table.timestamps();
            table.unique(["tahun", "bulan", "jenis_pelayanan"]);
        })
        .await
}
