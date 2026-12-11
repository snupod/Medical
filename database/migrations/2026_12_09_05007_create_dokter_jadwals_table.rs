use laravel::db::Transaction;

/// Jadwal praktik dokter; satu baris per hari seperti lama (indeks, tanpa kunci asing).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dokter_jadwals", |table| {
            table.id();
            table.big_integer("dokter_id").unsigned().index();
            table.string("hari");
            table.time("jam_mulai").nullable();
            table.time("jam_selesai").nullable();
            table.integer("kuota").unsigned().default(0);
            table.boolean("aktif").default(false);
            table.timestamps();
        })
        .await
}
