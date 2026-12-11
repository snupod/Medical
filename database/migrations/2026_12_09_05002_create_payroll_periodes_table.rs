use laravel::db::Transaction;

/// Periode penggajian bulanan; `harga_lock` menandai periode yang sudah ditutup.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payroll_periodes", |table| {
            table.id();
            table.date("periode").unique();
            // Lama: bila terisi, data gaji periode ini tidak boleh diubah lagi.
            table.boolean("harga_lock").default(false);
            table.string("catatan").length(200).nullable();
            table.timestamps();
        })
        .await
}
