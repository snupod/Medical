use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_soap_bidans", |table| {
            table.id();
            // Nama pengguna yang terakhir menyimpan baris ini (stempel audit).
            table.string("user_input").nullable();
            table.string("nomor_rm");
            table.string("nama");
            table.string("no_rawat");
            table.string("seks").nullable();
            table.string("penjamin").nullable();
            table.date("tanggal_lahir").nullable();
            table.string("umur").nullable();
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
            table.long_text("anamnesa").nullable();
            table.long_text("assesmen").nullable();
            table.long_text("expertise").nullable();
            table.long_text("evaluasi").nullable();
            table.long_text("plan").nullable();
            table.string("files").nullable();
            table.string("status_apotek").default("");
            table.timestamps();

            table.index("no_rawat");
        })
        .await
}
