use laravel::db::Transaction;

/// Master sarana rujukan (nama dan kodenyanya; pilihan halaman rujukan).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("saranas", |table| {
            table.id();
            table.string("nama");
            table.string("kode");
            table.timestamps();

            table.index("nama");
        })
        .await
}
