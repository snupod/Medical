use laravel::db::Transaction;

/// Antrean laporan ke Kemenkes per sistem (sirs, siranap, sitb, sisrute, rsonline): satu baris
/// per sistem + jenis + periode.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kemkes_laporan_antreans", |table| {
            table.id();
            table.string("sistem").length(20);
            table.string("jenis").length(60);
            table.date("periode_awal");
            table.date("periode_akhir").nullable();
            table.string("status_request").length(20).default("menunggu");
            table.json("payload").nullable();
            table.json("respons").nullable();
            table.integer("kode_http").unsigned().nullable();
            table.timestamp("kirim_pada").nullable();
            table.integer("percobaan").unsigned().default(0);
            table
                .foreign_id("buat_oleh")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
            table
                .unique(["sistem", "jenis", "periode_awal", "periode_akhir"])
                .name("kemkes_antrean_kunci_uq");
            table.index(["status_request", "sistem"]);
        })
        .await
}
