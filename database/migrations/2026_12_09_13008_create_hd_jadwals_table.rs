use laravel::db::Transaction;

/// Jadwal sesi hemodialisa 1-3 per pasien per tanggal; satu pasien tidak boleh ganda.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("hd_jadwals", |table| {
            table.id();
            table.integer("pasien_id").index();
            table.string("nama_pasien").length(191).nullable();
            table.string("no_rm").length(30).nullable();
            table
                .foreign_id("layanan_id")
                .nullable()
                .references("layanan_khususes")
                .null_on_delete();
            table.date("tanggal");
            table.integer("sesi");
            table.string("status").length(20).default("terjadwal");
            table.text("catatan").nullable();
            table.timestamps();

            table.unique(["pasien_id", "tanggal", "sesi"]);
        })
        .await
}
