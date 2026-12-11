use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("surats", |table| {
            table.id();
            // Nomor dokumen `ymd-0001` dari pencacah `nomor_dokumens`.
            table.string("nomor").length(30);
            table.unique(["nomor"]).name("surat_nomor_uq");
            table.foreign_id("pendaftaran_id").references("pendaftarans").cascade_on_delete();
            // sakit | sehat | kelahiran | opname | transfer
            table.string("jenis").length(20);
            table.timestamp("tanggal");
            // Isi spesifik per jenis (hari sakit, diagnosis, data bayi, dsb.).
            table.json("detail");
            table.integer("petugas").nullable();
            table.timestamps();

            // Satu surat per jenis per kunjungan.
            table.unique(["pendaftaran_id", "jenis"]).name("surat_kunjungan_jenis_uq");
            table.index("pendaftaran_id");
        })
        .await
}
