use laravel::db::Transaction;

/// Status panggilan antrian pendaftaran per kunjungan (dipakai MJKN dan monitor).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pendaftaran_statuses", |table| {
            table.id();
            table.string("nomor_rm");
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.string("nomor_register");
            // Id pendaftaran yang lama disimpan sebagai teks.
            table.foreign_id("register_id").nullable().references("pendaftarans").cascade_on_delete();
            // Teks `YYYY-MM-DD HH:MM:SS`, persis kolom `tanggal_kujungan` kunjungannya.
            table.string("tanggal_kujungan");
            table.string("status_panggil");
            table.string("status_pendaftaran");
            table.string("Status_aplikasi").nullable();
            table.timestamps();

            // Pencarian utamanya menurut nomor register.
            table.index("nomor_register");
        })
        .await
}
