use laravel::db::Transaction;

/// Logbook kegiatan residen; disahkan pembimbing lewat penanda `diverifikasi`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("residensi_logbooks", |table| {
            table.id();
            table
                .foreign_id("jadwal_id")
                .references("residensi_jadwals")
                .cascade_on_delete();
            table.text("kegiatan");
            table.boolean("diverifikasi").default(false);
            table.big_integer("diverifikasi_oleh").unsigned().nullable();
            table.timestamps();
            table.index("jadwal_id");
        })
        .await
}
