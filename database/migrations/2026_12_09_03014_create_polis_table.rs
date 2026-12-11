use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("polis", |table| {
            table.id();
            table.string("nama");
            // Kode poli BPJS: unik (penguatan atas validasi `unique` aplikasi lama).
            table.string("kode").unique();
            table.string("jenis");
            table.timestamps();
        })
        .await
}
