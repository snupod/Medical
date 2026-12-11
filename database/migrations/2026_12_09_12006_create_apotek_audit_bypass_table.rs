use laravel::db::Transaction;

/// Jejak audit petugas yang melewati aturan keselamatan obat beserta alasannya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apotek_audit_bypass", |table| {
            table.id();
            table.string("episode_ref").length(100);
            table.string("kode_barang").length(100);
            table.string("nama_barang").length(191);
            table.string("jenis_pelanggaran").length(60);
            table.json("rincian");
            table.text("alasan");
            table
                .foreign_id("disetujui_oleh")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("disetujui_pada").nullable();
            table.timestamps();

            table.index(["episode_ref"]);
            table.index(["disetujui_oleh"]);
            table.index(["jenis_pelanggaran"]);
        })
        .await
}
