use laravel::db::Transaction;

/// Rincian barang yang diminta pada satu permintaan.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permintaan_barang_details", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_request");
            table.string("kode_obat_alkes");
            table.string("nama_obat_alkes");
            table.integer("qty");
            table.string("jenis_barang").nullable();
            table.timestamps();
            table.index("kode_request");
        })
        .await
}
