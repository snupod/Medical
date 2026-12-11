use laravel::db::Transaction;

/// Hasil pemeriksaan kesehatan satu sistem bridging; dipakai dasbor dan perintah pemeriksaan.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bridging_kesehatans", |table| {
            table.id();
            table.string("sistem").length(30);
            table.string("endpoint").length(191).nullable();
            table.string("status").length(25).default("belum_dikonfigurasi");
            table.integer("kode_http").unsigned().nullable();
            table.integer("latency_ms").unsigned().nullable();
            table.string("pesan").length(255).nullable();
            table.timestamp("diperiksa_pada").nullable();
            table.timestamps();
            table.index(["sistem", "diperiksa_pada"]);
        })
        .await
}
