use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanans", |table| {
            table.id();
            // Nama pengguna yang terakhir menyimpan baris ini (stempel audit).
            table.string("user_input").nullable();
            table.string("nomor_rm");
            // Aplikasi lama menyimpan id pasien, poli, dan dokter sebagai teks tanpa kunci
            // asing; datanya milik modul lain, jadi kuncinya tetap teks (lihat `PERUBAHAN`).
            table.string("pasien_id");
            table.string("nomor_register").unique();
            table.date("tanggal_kujungan");
            table.string("poli_id");
            table.string("dokter_id");
            table.string("kunjungan").nullable();
            table.string("status").nullable();
            table.timestamps();

            // Dasbor pelayanan selalu membaca kunjungan hari ini, terbaru dahulu.
            table.index(["tanggal_kujungan", "created_at"]);
        })
        .await
}
