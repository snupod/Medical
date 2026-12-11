use laravel::db::Transaction;

/// Pasangan kunjungan dan loket monitor: 1=menunggu, 2=sedang dilayani, 3=selesai,
/// 4=diganti yang lain.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("loket_assignments", |table| {
            table.id();
            table.string("nomor_register");
            table
                .foreign_id("monitor_loket_id")
                .nullable()
                .references("monitor_lokets")
                .cascade_on_delete();
            table.integer("status").default(1);
            table.timestamp("assigned_at").nullable();
            table.timestamps();

            table.index("nomor_register");
            table.index(["monitor_loket_id", "status"]);
        })
        .await
}
