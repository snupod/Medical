use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_soap_konfirmasi", |table| {
            table.id();
            // Nama pengguna yang terakhir menyimpan baris ini (stempel audit).
            table.string("user_input").nullable();
            table.string("nomor_rm");
            table.string("nama");
            table.string("no_rawat");
            table.string("seks").nullable();
            table.string("penjamin").nullable();
            table.string("tanggal_lahir").nullable();
            table.string("umur").nullable();
            table.text("keterangan").nullable();
            table.timestamps();

            table.index("nomor_rm");
            table.index("no_rawat");
        })
        .await
}
