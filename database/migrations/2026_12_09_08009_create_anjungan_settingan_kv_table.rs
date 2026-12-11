use laravel::db::Transaction;

/// Konfigurasi layar kiosk anjungan berpasangan kunci-nilai.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("anjungan_settingan_kv", |table| {
            table.id();
            table.string("kunci").length(60).unique();
            table.text("nilai").nullable();
            table.timestamps();
        })
        .await
}
