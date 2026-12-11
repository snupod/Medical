use laravel::db::Transaction;

/// Subspesialis medis (data induk); `id_spesialis` menunjuk spesialisnya, seperti nama kolom lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subspesialis", |table| {
            table.id();
            table.string("nama");
            table.string("kode");
            table.string("kode_rujukan");
            table.big_integer("id_spesialis").unsigned().index();
            table.timestamps();
        })
        .await
}
