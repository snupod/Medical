use laravel::db::Transaction;

/// Riwayat harga jual klinik per masuk barang.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("daftar_harga_jual_kliniks", |table| {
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
            table.string("jenis").default("klinik");
            table.timestamps();
        })
        .await
}
