use laravel::db::Transaction;

/// Kehadiran harian pegawai: satu baris per pengguna per hari.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("absensis", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .references("users")
                .cascade_on_delete();
            table.date("tanggal");
            table.time("jam_masuk").nullable();
            table.time("jam_keluar").nullable();
            table.string("status").length(20);
            table.string("catatan").nullable();
            table.timestamps();
            table.unique(["user_id", "tanggal"]);
        })
        .await
}
