use laravel::db::Transaction;

/// Bacaan radiologi: temuan dan kesan tulisan radiolog, bukan angka hitungan sistem.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("radiologi_hasils", |table| {
            table.id();
            table.foreign_id("radiologi_order_id").constrained().cascade_on_delete();
            table.foreign_id("radiologi_order_item_id").nullable().constrained().cascade_on_delete();
            table.text("temuan").nullable();
            table.text("kesan").nullable();
            // Penunjuk apakah radiolog menilai temuan abnormal; tidak dihitung otomatis.
            table.boolean("abnormal").default(false);
            // Identifier studi DICOM untuk merujuk citra.
            table.string("study_instance_uid").length(100).nullable();
            table.integer("dibaca_oleh").nullable();
            table.timestamp("dibaca_pada").nullable();
            table.timestamps();

            table.index("radiologi_order_id").name("radiologi_hasils_order_idx");
        })
        .await
}
