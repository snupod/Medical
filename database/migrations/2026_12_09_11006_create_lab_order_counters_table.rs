use laravel::db::Transaction;

/// Penghitung nomor order laboratorium harian, dipakai bersama kunci baris saat membuat nomor.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lab_order_counters", |table| {
            table.id();
            table.date("tanggal").unique();
            table.integer("last_number").default(0);
            table.timestamps();
        })
        .await
}
