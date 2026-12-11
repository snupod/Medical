use laravel::db::Transaction;

/// Monitor apotek: satu baris pasien aktif yang dipanggil operator beserta tanda tangan dan
/// pernyataan persetujuannya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("status_monitor_apoteks", |table| {
            table.id();
            table.string("no_rawat").nullable();
            table.long_text("signature").nullable();
            table.json("statements").nullable();
            table.timestamps();
        })
        .await
}
