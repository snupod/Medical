use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_rujukan_detail", |table| {
            table.id();
            // Kunci ke `pelayanan_rujukan`; revisi rujukan membuat baris baru.
            table.big_integer("pelayanan_rujukan_id");
            table.string("jenis_rujukan").nullable();
            table.string("tujuan_rujukan").nullable();
            table.string("opsi_rujukan").nullable();
            table.string("sarana").nullable();
            table.string("kategori_rujukan").nullable();
            table.string("alasan_tacc").nullable();
            table.string("spesialis_kode").nullable();
            table.string("sub_spesialis").nullable();
            table.string("tujuan_rujukan_spesialis").nullable();
            table.string("igd_rujukan_khusus").nullable();
            table.string("subspesialis_khusus").nullable();
            table.date("tanggal_rujukan_khusus").nullable();
            table.string("tujuan_rujukan_khusus").nullable();
            // Informasi faskes tujuan dari pilihan PCare/daftar lokal.
            table.string("nama_faskes").nullable();
            table.text("alamat_faskes").nullable();
            table.string("telepon_faskes").nullable();
            table.string("kelas").nullable();
            table.string("kecamatan").nullable();
            table.string("jarak").nullable();
            table.string("jam_buka").nullable();
            table.string("kapasitas").nullable();
            table.string("jumlah_rujukan").nullable();
            table.string("persentase_kapasitas").nullable();
            // Jejaw kiriman BPJS: payload rujukan lanjut dan jawabannya.
            table.text("rujukan_lanjut").nullable();
            table.string("kode_sip").nullable();
            table.text("response_bpjs").nullable();
            table.timestamps();

            table.index("pelayanan_rujukan_id");
        })
        .await
}
