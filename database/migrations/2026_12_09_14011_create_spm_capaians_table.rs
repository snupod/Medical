use laravel::db::Transaction;

/// Capaian SPM per indikator dan periode bulanan YYYY-MM; idempoten per pasangannya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spm_capaians", |table| {
            table.id();
            table.string("indikator").length(100);
            table.double("target");
            table.double("capaian");
            table.string("periode").length(7);
            table.timestamps();

            table.unique(["indikator", "periode"]);
        })
        .await
}
