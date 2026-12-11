use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_soap_dokter_diets", |table| {
            table.id();
            table.string("nomor_rm");
            table.string("nama");
            table.string("no_rawat");
            table.string("seks");
            table.string("penjamin");
            // Lama teks; kini tanggal (lihat `PERUBAHAN`).
            table.date("tanggal_lahir").nullable();
            table.string("jenis_diet").nullable();
            table.string("jenis_diet_makanan").nullable();
            table.string("jenis_diet_makanan_tidak").nullable();
            table.timestamps();

            // Diet di-upsert per jenis, makanan, dan pantangan supaya tidak ganda.
            table.index("no_rawat");
        })
        .await
}
