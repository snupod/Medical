use laravel::db::Transaction;

/// Stok kantong darah per golongan, rhesus, dan komponen.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bank_darahs", |table| {
            table.id();
            table.string("golongan").length(3);
            table.string("rhesus").length(2);
            table.string("komponen").length(40);
            table.integer("jumlah_kantong").default(0);
            table.date("kedaluwarsa").nullable();
            table.timestamps();

            table.index(["golongan", "komponen"]);
        })
        .await
}
