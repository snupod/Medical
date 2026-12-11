use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_soap_dokter_tindakans", |table| {
            table.id();
            table.string("nomor_rm");
            table.string("nama");
            table.string("no_rawat");
            table.string("seks");
            table.string("penjamin");
            // Lama teks; kini tanggal (lihat `PERUBAHAN`).
            table.date("tanggal_lahir").nullable();
            table.string("kode_tindakan").nullable();
            table.string("jenis_tindakan").nullable();
            table.string("kategori_tindakan").nullable();
            table.string("jenis_pelaksana").nullable();
            table.string("harga").nullable();
            // Jejak kepatuhan harga: 'matriks', 'master', atau 'manual'.
            table.string("sumber_tarif").length(20).nullable();
            table.string("nomor_sk").length(100).nullable();
            table.date("tanggal_sk").nullable();
            // '0' berarti menunggu kasir.
            table.string("status_kasir").default("0");
            table.timestamps();

            // Baris tanpa kode tindakan unik per kunjungan dipakai kasir.
            table.index("no_rawat");
        })
        .await
}
