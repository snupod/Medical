use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pasien_histories", |table| {
            table.id();
            // Nama pengguna yang mencatat riwayat ini (stempel audit).
            table.string("user_input").nullable();
            table.string("no_rm");
            table.string("nama");
            // Dokumen JSON utuh dari modul yang mencatat (mis. SOAP dokter), dibaca apa adanya.
            table.long_text("history");
            table.timestamps();

            // Riwayat selalu dibaca per pasien, terbaru dahulu; aplikasi lama tanpa indeks di sini.
            table.index(["no_rm", "created_at"]);
        })
        .await
}
