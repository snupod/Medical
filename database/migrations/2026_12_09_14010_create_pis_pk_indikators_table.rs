use laravel::db::Transaction;

/// Nilai satu indikator IKS (IKS01..IKS12) pada satu keluarga PIS-PK.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pis_pk_indikators", |table| {
            table.id();
            table
                .foreign_id("keluarga_id")
                .references("pis_pk_keluargas")
                .cascade_on_delete();
            table.string("kode").length(10);
            table.boolean("nilai").default(false);
            table.boolean("berlaku").default(true);
            table.timestamps();

            table.unique(["keluarga_id", "kode"]);
        })
        .await
}
