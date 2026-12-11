use laravel::db::Transaction;

/// Satu item order laboratorium adalah satu jenis pemeriksaan dari bidang/sub-bidangnya;
/// `parameter_ids` menentukan hasil apa saja yang diminta.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lab_order_items", |table| {
            table.id();
            table.foreign_id("lab_order_id").constrained().cascade_on_delete();
            table.string("nama").length(150);
            table.string("bidang").length(150).nullable();
            table.string("sub_bidang").length(150).nullable();
            // Parameter yang diminta; hasil diturunkan dari daftar ini.
            table.json("parameter_ids").nullable();
            // Harga per item pemeriksaan agar dapat ditagihkan.
            table.decimal("tarif", 14, 2).nullable();
            table.enumeration("status", ["menunggu", "diambil", "selesai"]).default("menunggu");
            table.timestamps();

            table.index(["lab_order_id", "status"]);
        })
        .await
}
