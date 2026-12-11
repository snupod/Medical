use laravel::db::Transaction;

/// Faktur pembelian obat atau inventaris (kolom nominal lama bertipe teks).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembelians", |table| {
            table.id();
            table.string("nomor_faktur");
            table.string("kategori_pembelian").nullable();
            table.string("supplier").nullable();
            table.string("no_po_sp").nullable();
            table.string("no_faktur_supplier").nullable();
            table.string("no_surat_jalan").nullable();
            table.string("tanggal_terima_barang").nullable();
            table.string("tanggal_faktur").nullable();
            table.string("tanggal_jatuh_tempo").nullable();
            table.string("pajak_ppn").nullable();
            table.string("metode_hna").nullable();
            table.string("diskon_header").nullable();
            table.string("sub_total").nullable();
            table.string("total_diskon").nullable();
            table.string("ppn_total").nullable();
            table.string("total");
            table.string("materai").nullable();
            table.string("koreksi").nullable();
            table.string("penerima_barang");
            table.string("jenis_pembelian").nullable();
            table.string("tgl_pembelian");
            table.timestamps();
            table.index("nomor_faktur");
        })
        .await
}
