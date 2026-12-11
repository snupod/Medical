use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("asuransis", |table| {
            table.id();
            table.string("nama");
            table.string("kode").nullable();
            table.string("jenis_asuransi");
            table.string("verif_pasien");
            table.string("filter_obat");
            // Lama menyimpannya sebagai teks; kini tanggal (lihat `PERUBAHAN`).
            table.date("tanggal_mulai");
            table.date("tanggal_akhir");
            table.string("alamat_asuransi").nullable();
            table.string("no_telp_asuransi").nullable();
            table.string("faksimil").nullable();
            table.string("pic").nullable();
            table.string("no_telp_pic").nullable();
            table.string("jabatan_pic").nullable();
            table.string("bank").nullable();
            table.string("no_rekening").nullable();
            table.timestamps();

            table.foreign_id("bank_id").nullable().references("banks").null_on_delete();
            table.index("bank_id");
        })
        .await
}
