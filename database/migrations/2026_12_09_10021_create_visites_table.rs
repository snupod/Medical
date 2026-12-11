use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("visites", |table| {
            table.id();
            // Kunci ke kunjungan (`pendaftarans`) dan pasien milik modul lain; lama tanpa
            // kunci asing, kuncinya tetap telanjang karena tabelnya belum tentu ada.
            table.big_integer("pendaftaran_id").nullable();
            table.big_integer("pasien_id").nullable();
            table.big_integer("dokter_id");
            table.date("tanggal");
            table.time("jam").nullable();
            table.text("catatan").nullable();
            // 'terjadwal', 'selesai', atau 'batal'.
            table.string("status").length(20).default("terjadwal");
            table.big_integer("dibuat_oleh").nullable();
            table.timestamps();

            table.index("pendaftaran_id");
            table.index("pasien_id");
            table.index("dokter_id");
            table.index("tanggal");
        })
        .await
}
