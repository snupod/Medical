use laravel::db::Transaction;

/// Pengaturan persentase harga jual gudang utama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("setting_harga_jual_utamas", |table| {
            table.id();
            table.string("harga_jual_1");
            table.string("harga_jual_2");
            table.string("harga_jual_3");
            table.string("setting_waktu").nullable();
            table.string("satuan_waktu").nullable();
            table.timestamps();
        })
        .await
}
