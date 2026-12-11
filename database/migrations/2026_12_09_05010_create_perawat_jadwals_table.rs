use laravel::db::Transaction;

/// Jadwal praktik perawat. Aplikasi lama tidak pernah menulis atau membaca tabel ini (lihat
/// `PERUBAHAN`); ia tetap dibuat supaya paritas skemanya terjaga.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("perawat_jadwals", |table| {
            table.id();
            table.big_integer("perawat_id").unsigned().index();
            table.string("hari").length(20);
            table.time("jam_mulai").nullable();
            table.time("jam_selesai").nullable();
            table.integer("kuota").default(0);
            table.boolean("aktif").default(false);
            table.timestamps();
        })
        .await
}
