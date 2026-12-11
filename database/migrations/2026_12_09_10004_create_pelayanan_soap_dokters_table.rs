use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_soap_dokters", |table| {
            table.id();
            // Nama pengguna yang terakhir menyimpan baris ini (stempel audit).
            table.string("user_input").nullable();
            table.string("nomor_rm");
            table.string("nama");
            table.string("no_rawat");
            table.string("seks");
            table.string("penjamin");
            // Lama teks; kini tanggal (lihat `PERUBAHAN`).
            table.date("tanggal_lahir").nullable();
            table.string("umur").nullable();
            // Isi JSON `tableData` dari halaman lama, dibaca apa adanya.
            table.long_text("table_data").nullable();
            table.string("sistol").nullable();
            table.string("distol").nullable();
            table.string("tensi").nullable();
            table.string("suhu").nullable();
            table.string("nadi").nullable();
            table.string("rr").nullable();
            table.string("tinggi").nullable();
            table.string("berat").nullable();
            table.string("spo2").nullable();
            table.string("lingkar_perut").nullable();
            table.string("nilai_bmi").nullable();
            table.string("status_bmi").nullable();
            table.string("jenis_alergi").nullable();
            table.string("alergi").nullable();
            table.tiny_integer("eye").nullable();
            table.tiny_integer("verbal").nullable();
            table.tiny_integer("motorik").nullable();
            table.long_text("htt").nullable();
            table.text("anamnesa").nullable();
            table.long_text("assesmen").nullable();
            table.long_text("expertise").nullable();
            table.long_text("evaluasi").nullable();
            table.long_text("plan").nullable();
            table.string("files").nullable();
            // '1' berarti resep kosong (apotek bisa lewat), '0' berarti menunggu apotek.
            table.string("status_apotek").default("0");
            table.timestamps();

            table.index("no_rawat");
        })
        .await
}
