use laravel::db::Transaction;

/// Nomor antrian pasien dari jalur mandiri (pendaftaran online dan MJKN).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("antrian__pasiens", |table| {
            table.id();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.string("prefix");
            table.integer("nomor");
            table.date("tanggal").nullable();
            table.timestamps();

            table.index("pasien_id");
        })
        .await
}
