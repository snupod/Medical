use laravel::db::Transaction;

/// Restriksi dimensi pasien: jenis kelamin dan rentang usia (dua dimensi tersisa dari tujuh
/// dimensi restriksi SIMGOS).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apotek_restriksi_dimensis", |table| {
            table.id();
            table.string("kode_barang").length(100);
            table.string("dimensi").length(20);
            table.enumeration("jenis_kelamin", ["L", "P"]).nullable();
            table.tiny_integer("usia_min").nullable();
            table.tiny_integer("usia_max").nullable();
            table.string("catatan").length(500).nullable();
            table.boolean("aktif").default(true);
            table.timestamps();

            table.index(["kode_barang", "aktif"]);
        })
        .await
}
