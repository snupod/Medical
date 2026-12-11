use laravel::db::Transaction;

/// Riwayat harga jual gudang utama per masuk barang.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("daftar_harga_juals", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_obat_alkes");
            table.string("nama_obat_alkes");
            table.string("harga_dasar");
            table.string("harga_jual_1").nullable();
            table.string("harga_jual_2").nullable();
            table.string("harga_jual_3").nullable();
            table.string("diskon");
            table.string("ppn");
            table.string("tanggal_obat_masuk");
            // `utama` atau `klinik`.
            table.string("jenis").default("utama");
            table.timestamps();
            table.index(["kode_obat_alkes", "jenis"]);
        })
        .await
}
