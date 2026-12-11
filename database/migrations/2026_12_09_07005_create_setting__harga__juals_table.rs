use laravel::db::Transaction;

/// Pengaturan persentase harga jual klinik (`setting__harga__juals` lama).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("setting__harga__juals", |table| {
            table.id();
            table.string("harga_jual_1");
            table.string("harga_jual_2");
            table.string("harga_jual_3");
            table.string("embalase_poin");
            table.string("setting_waktu").nullable();
            table.string("satuan_waktu").nullable();
            table.timestamps();
        })
        .await
}
