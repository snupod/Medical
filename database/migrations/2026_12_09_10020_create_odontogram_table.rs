use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("odontogram", |table| {
            table.id();
            // Nama pengguna yang mencatat gigi ini (stempel audit).
            table.string("user_input").nullable();
            table.string("nomor_rm").nullable();
            table.string("nama").nullable();
            table.string("no_rawat");
            table.string("seks").nullable();
            table.string("penjamin").nullable();
            table.date("tanggal_lahir").nullable();
            table.string("tooth_number");
            table.string("diagnosis_code");
            table.string("diagnosis_name").nullable();
            table.string("procedure_code").nullable();
            table.string("procedure_name").nullable();
            table.timestamps();

            // Odontogram disinkronkan (hapus lalu isi ulang) per kunjungan.
            table.index("no_rawat");
        })
        .await
}
