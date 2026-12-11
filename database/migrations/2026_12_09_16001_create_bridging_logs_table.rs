use laravel::db::Transaction;

/// Jejak setiap panggilan bridging (audit): sistem, endpoint, isi, kode HTTP, dan durasinya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bridging_logs", |table| {
            table.id();
            table.string("sistem").length(20);
            table.string("endpoint").length(191).nullable();
            table.string("metode").length(10).default("POST");
            table.json("headers").nullable();
            table.json("request").nullable();
            table.json("response").nullable();
            table.integer("kode_http").unsigned().nullable();
            table.integer("durasi_ms").unsigned().nullable();
            table.string("ip_asal").length(60).nullable();
            table.string("user_input").length(100).nullable();
            table.timestamps();
            table.index(["sistem"]);
        })
        .await
}
