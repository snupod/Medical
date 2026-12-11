use laravel::db::Transaction;

/// Master ICD-9CM (tindakan).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("icd9s", |table| {
            table.id();
            table.string("kode").unique();
            table.string("nama");
            table.timestamps();

            table.index("kode");
            table.index("nama");
        })
        .await
}
