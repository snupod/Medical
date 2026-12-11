use laravel::db::Transaction;

/// Menu makan per nama hari; menu boleh kosong pada pesanan agar pesanan tetap tercatat.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gizi_menu_makans", |table| {
            table.id();
            table.string("nama").length(120);
            table.string("hari").length(10);
            table.string("jenis").length(20);
            table.decimal("harga", 14, 2).default(0.0);
            table.timestamps();
        })
        .await
}
