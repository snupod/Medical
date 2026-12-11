use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_statuses", |table| {
            table.id();
            table.string("nomor_register");
            // Aplikasi lama menyimpannya tanpa kunci asing; datanya milik modul lain.
            table.big_integer("pasien_id").nullable();
            table.timestamp("tanggal_kujungan").nullable();
            // Mesin status: daftar 0/2/3, perawat 0..3, dokter dan bidan 0/1/2/3/4.
            table.tiny_integer("status_daftar").default(0);
            table.tiny_integer("status_perawat").default(0);
            table.tiny_integer("status_dokter").default(0);
            table.tiny_integer("status_bidan").default(0);
            table.timestamp("waktu_panggil_dokter").nullable();
            table.timestamp("waktu_panggil_bidan").nullable();
            table.timestamps();

            table.index("nomor_register");
        })
        .await
}
