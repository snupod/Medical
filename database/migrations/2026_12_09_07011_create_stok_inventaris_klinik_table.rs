use laravel::db::Transaction;

/// Stok inventaris klinik per pembelian.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stok_inventaris_klinik", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_pembelian");
            table.string("kode_barang");
            table.string("nama_barang");
            table.string("kategori_barang");
            table.string("jenis_barang");
            table.integer("qty_barang");
            table.string("harga_barang");
            table.string("masa_akhir_penggunaan").nullable();
            table.string("tanggal_pembelian");
            table.string("detail_barang");
            table.string("lokasi").nullable();
            table.string("penanggung_jawab").nullable();
            table.string("kondisi").nullable();
            table.string("no_seri").nullable();
            table.timestamps();
            table.index("kode_barang");
        })
        .await
}
