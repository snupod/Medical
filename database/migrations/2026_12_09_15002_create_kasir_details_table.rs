use laravel::db::Transaction;

/// Rincian satu faktur kasir: tindakan, obat, atau diskon yang dibayar bersama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kasir_details", |table| {
            table.id();
            table.string("kode_faktur").length(40);
            table.string("no_rawat").length(40).nullable();
            table.string("no_rm").length(20);
            table.string("nama_obat_tindakan").length(191).nullable();
            table.decimal("harga_obat_tindakan", 14, 2).nullable();
            table.string("pelaksana").length(100).nullable();
            table.decimal("qty", 12, 2).default(1.0);
            table.decimal("subtotal", 14, 2).default(0.0);
            table.string("nama_diskon").length(191).nullable();
            table.decimal("harga_diskon", 14, 2).nullable();
            table.decimal("total", 14, 2).default(0.0);
            table.date("tanggal");
            table.timestamps();
            table.index(["kode_faktur"]);
        })
        .await
}
