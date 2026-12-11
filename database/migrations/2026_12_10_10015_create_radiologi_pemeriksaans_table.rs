use laravel::db::Transaction;

/// Master pemeriksaan radiologi: satu nama per pemeriksaan, menunjuk jenisnya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("radiologi_pemeriksaans", |table| {
            table.id();
            table.string("nama").length(255);
            table.integer("id_jenis");
            table.timestamps();

            table.index("id_jenis").name("radiologi_pemeriksaans_id_jenis_foreign");
        })
        .await
}
