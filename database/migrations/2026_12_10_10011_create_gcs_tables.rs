use laravel::db::Transaction;

/// Empat tabel komponen GCS: mata, verbal, motorik, dan kesadaran. Data referensinya dibawa
/// dari aplikasi lama; di sini hanya dibaca (pilihan dropdown SOAP dan triase).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gcs_eyes", |table| {
            table.id();
            table.string("nama");
            table.string("skor");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("gcs_verbals", |table| {
            table.id();
            table.string("nama");
            table.string("skor");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("gcs_motoriks", |table| {
            table.id();
            table.string("nama");
            table.string("skor");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("gcs_kesadarans", |table| {
            table.id();
            table.string("nama");
            table.string("skor");
            table.string("kode");
            table.timestamps();
        })
        .await
}
