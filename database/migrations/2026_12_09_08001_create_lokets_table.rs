use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lokets", |table| {
            table.id();
            // Nama loket menjadi prefix nomor antrian (mis. `A` di `A-12`).
            table.string("nama");
            table.foreign_id("poli_id").nullable().references("polis").null_on_delete();
            table.timestamps();
        })
        .await
}
