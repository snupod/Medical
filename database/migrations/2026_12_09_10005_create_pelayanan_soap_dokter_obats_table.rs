use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_soap_dokter_obats", |table| {
            table.id();
            table.string("nomor_rm");
            table.string("nama");
            table.string("no_rawat");
            table.string("seks");
            table.string("penjamin");
            // Tanggal lahir lama `date` tanpa nullable; baris dummy bisa tanpa tanggal.
            table.date("tanggal_lahir").nullable();
            table.string("penanda");
            table.integer("racikan_id").nullable();
            table.string("nama_racikan").nullable();
            table.string("nama_obat");
            table.string("jumlah_diberikan").nullable();
            table.string("instruksi");
            table.string("signa");
            table.text("signa_deskriptif").nullable();
            table.string("signa_frekuensi_obat").nullable();
            table.string("signa_frekuensi_hari").nullable();
            table.string("signa_dosis").nullable();
            table.string("signa_durasi").nullable();
            table.string("signa_durasi_satuan").nullable();
            table.string("satuan_gudang");
            table.string("satuan_signa").nullable();
            table.string("penggunaan");
            table.string("dtd").nullable();
            table.string("dtd_mode").nullable();
            table.string("dtd_satuan").nullable();
            table.timestamps();

            // Resep disinkronkan (hapus lalu isi ulang) per kunjungan dan dibaca apotek.
            table.index("no_rawat");
        })
        .await
}
