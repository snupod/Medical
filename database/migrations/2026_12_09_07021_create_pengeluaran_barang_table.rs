use laravel::db::Transaction;

/// Header pengeluaran barang: retur ke supplier atau keluar tak terduga.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pengeluaran_barang", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_barang_keluar");
            table.string("jenis_pengeluaran");
            table.string("supplier_id").nullable();
            table.date("tanggal_return");
            table.string("nama_pemeriksa");
            table.string("nama_approver");
            table.text("keterangan").nullable();
            table.timestamps();
            table.index("kode_barang_keluar");
        })
        .await
}
