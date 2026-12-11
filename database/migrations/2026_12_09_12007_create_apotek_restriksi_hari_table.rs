use laravel::db::Transaction;

/// Restriksi hari: obat tertentu hanya boleh diberikan pada hari tertentu (ISO-8601, 1 = Senin).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apotek_restriksi_hari", |table| {
            table.id();
            table.string("kode_barang").length(100);
            table.tiny_integer("hari");
            table.string("catatan").length(500).nullable();
            table.boolean("aktif").default(true);
            table.timestamps();

            table.unique(["kode_barang", "hari"]);
        })
        .await
}
