use laravel::db::Transaction;

/// Arus linen kotor dan bersih per tanggal.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("laundries", |table| {
            table.id();
            table.string("jenis_linen").length(80);
            table.integer("qty_kotor").default(0);
            table.integer("qty_bersih").default(0);
            table.date("tanggal");
            table.string("catatan").nullable();
            table.timestamps();

            table.index(["tanggal"]);
        })
        .await
}
