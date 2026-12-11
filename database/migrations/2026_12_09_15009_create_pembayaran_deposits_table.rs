use laravel::db::Transaction;

/// Kartu deposit pasien: setor atau tarik dengan saldo berjalan; saldo tidak boleh negatif.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembayaran_deposits", |table| {
            table.id();
            table.string("nomor").length(30).unique();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.string("jenis").length(10).default("setor");
            table.decimal("nominal", 14, 2);
            table.decimal("saldo", 14, 2);
            table.timestamp("tanggal");
            table.string("referensi").length(191).nullable();
            table.foreign_id("petugas").nullable().references("users").null_on_delete();
            table.timestamps();
            table.index(["pasien_id"]);
        })
        .await
}
