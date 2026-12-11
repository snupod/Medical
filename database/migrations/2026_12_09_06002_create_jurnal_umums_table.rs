use laravel::db::Transaction;

/// Jurnal umum; seimbang dan belum diposting saat dibuat.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("jurnal_umums", |table| {
            table.id();
            table.string("nomor").length(40).unique();
            table.date("tanggal");
            table.string("keterangan").length(200).nullable();
            table.decimal("total_debit", 14, 2).default(0.0);
            table.decimal("total_kredit", 14, 2).default(0.0);
            table.boolean("seimbang").default(false);
            table.boolean("diposting").default(false);
            table.timestamps();
        })
        .await
}
