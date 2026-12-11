use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_permintaans", |table| {
            table.id();
            // Nama pengguna yang terakhir menyimpan baris ini (stempel audit).
            table.string("user_input").nullable();
            table.string("nomor_rm").nullable();
            table.string("no_rawat");
            table.string("jenis_permintaan");
            table.string("judul").nullable();
            table.text("keterangan").nullable();
            table.json("detail_permintaan").nullable();
            table.date_time("tanggal_permintaan").nullable();
            // 0 draf, 1 diajukan, 2 diproses, 3 selesai/cetak.
            table.tiny_integer("status").default(0);
            table.timestamps();

            table.index(["no_rawat", "jenis_permintaan"]);
            table.index("jenis_permintaan");
        })
        .await
}
