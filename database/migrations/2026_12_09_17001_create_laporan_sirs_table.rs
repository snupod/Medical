use laravel::db::Transaction;

/// Laporan SIRS (RL1-RL5): satu baris per jenis + periode dengan payload beku dan status kiriman.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("laporan_sirs", |table| {
            table.id();
            table.string("jenis").length(20);
            table.string("periode").length(7);
            table.json("payload").nullable();
            table.string("status").length(20).default("draf");
            table.text("response").nullable();
            table.foreign_id("dibuat_oleh").nullable().references("users").null_on_delete();
            table.timestamps();
            table.unique(["jenis", "periode"]);
        })
        .await
}
