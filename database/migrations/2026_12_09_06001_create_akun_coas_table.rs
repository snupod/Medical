use laravel::db::Transaction;

/// Bagan akun (COA) untuk jurnal umum; kodenya unik seperti lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("akun_coas", |table| {
            table.id();
            table.string("kode").length(12).unique();
            table.string("nama").length(150);
            table.string("jenis").length(20);
            table.decimal("saldo_awal", 14, 2).default(0.0);
            table.boolean("aktif").default(true);
            table.timestamps();
        })
        .await
}
