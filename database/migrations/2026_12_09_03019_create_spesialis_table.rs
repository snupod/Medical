use laravel::db::Transaction;

/// Spesialis medis (data induk); kolomnya sama dengan aplikasi lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spesialis", |table| {
            table.id();
            table.string("nama");
            table.string("kode");
            table.timestamps();
        })
        .await
}
