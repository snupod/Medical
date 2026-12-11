use laravel::db::Transaction;

/// Stok barang milik satu depo; satu barang satu baris per depo.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("depo_stoks", |table| {
            table.id();
            table
                .foreign_id("depo_id")
                .references("depo_farmasis")
                .cascade_on_delete();
            table.string("kode_barang").length(50);
            table.string("nama_barang").length(150);
            table.string("satuan").length(20).default("pcs");
            table.decimal("qty", 14, 2).default(0.0);
            table.timestamps();

            table.unique(["depo_id", "kode_barang"]);
        })
        .await
}
