use laravel::db::Transaction;

/// Kategori tindakan medis (`kategori_tindakans`), master yang dibutuhkan halaman pembayaran
/// kasir dan master tindakan. Skema sama seperti aplikasi lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kategori_tindakans", |table| {
            table.id();
            table.string("nama");
            table.timestamps();
            table.index(["nama"]);
        })
        .await
}
