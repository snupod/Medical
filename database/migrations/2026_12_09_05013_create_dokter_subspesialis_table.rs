use laravel::db::Transaction;

/// Pemetaan dokter ke subspesialis; pasangannya unik dan `utama` tunggal per dokter.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dokter_subspesialis", |table| {
            table.id();
            table.big_integer("dokter_id").unsigned().index();
            table.big_integer("subspesialis_id").unsigned().index();
            table.boolean("utama").default(false);
            table.timestamps();
            table.unique(["dokter_id", "subspesialis_id"]);
        })
        .await
}
