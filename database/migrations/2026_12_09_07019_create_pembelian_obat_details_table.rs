use laravel::db::Transaction;

/// Rincian item obat/alkes pada satu faktur pembelian.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembelian_obat_details", |table| {
            table.id();
            table.string("nomor_faktur");
            table.string("nama_obat_alkes");
            table.string("kode_obat_alkes");
            table.string("qty");
            table.string("harga_satuan");
            table.string("diskon");
            table.string("exp");
            table.string("batch");
            table.string("sub_total");
            table.timestamps();
            table.index("nomor_faktur");
        })
        .await
}
