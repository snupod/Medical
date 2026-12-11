use laravel::db::Transaction;

/// Token layanan luar per sistem (mis. `satusehat`) beserta kedaluwarsanya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bridging_token_kuncis", |table| {
            table.id();
            table.string("sistem").length(20).unique();
            table.text("access_token").nullable();
            table.timestamp("kedaluwarsa").nullable();
            table.text("metadata_lain").nullable();
            table.timestamps();
        })
        .await
}
