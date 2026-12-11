use laravel::db::Transaction;

/// Poli yang dilayani satu loket monitor (satu loket boleh melayani banyak poli).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("monitor_loket_poli", |table| {
            table.id();
            table
                .foreign_id("monitor_loket_id")
                .references("monitor_lokets")
                .cascade_on_delete();
            table.foreign_id("poli_id").references("polis").cascade_on_delete();
            table.timestamps();
        })
        .await
}
