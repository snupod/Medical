use laravel::db::Transaction;

/// Angsuran piutang; urutannya unik per piutang dan tidak boleh terhapus begitu tercatat.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembayaran_piutang_angsurans", |table| {
            table.id();
            table.foreign_id("pembayaran_piutang_id").references("pembayaran_piutangs").cascade_on_delete();
            table.integer("urutan").unsigned();
            table.decimal("nominal", 14, 2);
            table.timestamp("tanggal");
            table.foreign_id("petugas").nullable().references("users").null_on_delete();
            table.unique(["pembayaran_piutang_id", "urutan"]);
        })
        .await
}
