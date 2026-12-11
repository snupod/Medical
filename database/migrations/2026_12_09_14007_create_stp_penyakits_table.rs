use laravel::db::Transaction;

/// Master penyakit surveilans STP/SKDR beserta ambang KLB-nya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stp_penyakits", |table| {
            table.id();
            table.string("kode").length(20).unique();
            table.string("nama").length(150);
            table.string("kategori").length(40);
            table.integer("klb_ambang").default(1);
            table.timestamps();
        })
        .await
}
