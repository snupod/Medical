use laravel::db::Transaction;

/// Rincian item inventaris pada satu faktur pembelian.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembelian_inventaris_details", |table| {
            table.id();
            table.string("kode");
            table.string("kode_barang");
            table.string("nama_barang");
            table.string("kategori_barang");
            table.string("jenis_barang");
            table.string("qty_barang");
            table.string("harga_barang");
            table.string("lokasi");
            table.string("kondisi");
            table.string("batch").nullable();
            table.string("masa_akhir_penggunaan");
            table.string("tanggal_pembelian");
            table.string("detail_barang");
            table.timestamps();
            table.index("kode");
        })
        .await
}
