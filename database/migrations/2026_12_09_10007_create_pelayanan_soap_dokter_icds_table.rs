use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_soap_dokter_icds", |table| {
            table.id();
            table.string("nomor_rm");
            table.string("nama");
            table.string("no_rawat");
            table.string("seks");
            table.string("penjamin");
            // Lama teks; kini tanggal (lihat `PERUBAHAN`).
            table.date("tanggal_lahir").nullable();
            // Satu baris gabungan: ICD-10 dan ICD-9 pada baris yang sama.
            table.string("nama_icd10").nullable();
            table.string("kode_icd10").nullable();
            table.string("priority_icd10").nullable();
            table.string("nama_icd9").nullable();
            table.string("kode_icd9").nullable();
            table.timestamps();

            table.index("no_rawat");
        })
        .await
}
