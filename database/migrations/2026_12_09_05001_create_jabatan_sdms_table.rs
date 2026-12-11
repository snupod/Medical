use laravel::db::Transaction;

/// Jabatan SDM untuk pegajian gaji; namanya unik seperti lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("jabatan_sdms", |table| {
            table.id();
            table.string("nama").length(120).unique();
            table.timestamps();
        })
        .await
}
