use laravel::db::Transaction;

/// Master alergi: kode, jenis, dan namanya (pilihan SOAP perawat/dokter).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("alergis", |table| {
            table.id();
            table.string("kode");
            table.string("jenis_alergi");
            table.string("nama");
            table.timestamps();

            table.index("nama");
        })
        .await
}
