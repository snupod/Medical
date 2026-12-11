use laravel::db::Transaction;

/// Item pemeriksaan order radiologi. Rujukan master pemeriksaan dan jenisnya boleh null dan
/// tanpa kunci asing sama seperti aplikasi lama, karena pemeriksaan belum tentu terdaftar.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("radiologi_order_items", |table| {
            table.id();
            table.foreign_id("radiologi_order_id").constrained().cascade_on_delete();
            table.integer("pemeriksaan_id").nullable();
            table.integer("jenis_id").nullable();
            table.string("nama_pemeriksaan").length(191);
            table.string("ruang_id").length(60).nullable();
            // Harga per item pemeriksaan agar dapat ditagihkan.
            table.decimal("tarif", 14, 2).nullable();
            table.timestamps();

            table.index("pemeriksaan_id").name("radiologi_items_pemeriksaan_idx");
        })
        .await
}
