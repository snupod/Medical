use laravel::db::Transaction;

/// Master tindakan medis (`tindakans`) beserta tarif perawat dan dokternya. Lama menyimpan
/// tariks dan id kategorinya sebagai teks; kini desimal dan kunci asing (lihat
/// `tests/paritas_skema.rs`). Dikonsumsi halaman pembayaran kasir (`tindakanTambahan`) dan
/// SOAP pelayanan.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tindakans", |table| {
            table.id();
            table.string("kode").unique();
            table.string("nama");
            table
                .foreign_id("kategori_id")
                .nullable()
                .references("kategori_tindakans")
                .null_on_delete();
            table.decimal("tarif_dokter", 14, 2).default(0.0);
            table.decimal("tarif_perawat", 14, 2).default(0.0);
            table.decimal("tarif_total", 14, 2).default(0.0);
            table.timestamps();
            table.index(["nama"]);
            table.index(["kategori_id"]);
        })
        .await
}
