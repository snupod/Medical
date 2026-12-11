use laravel::db::Transaction;

/// Peserta KB beserta jadwal kontrol ulang dan snapshot identitas pasiennya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kb_pesertas", |table| {
            table.id();
            table.integer("pasien_id").index();
            table.string("nama_pasien").length(150).nullable();
            table.string("no_rm").length(30).nullable();
            table.string("metode").length(20);
            table.date("tanggal_pasang");
            table.date("kontrol_berikutnya").nullable();
            table.string("status").length(20).default("aktif");
            table.timestamps();
        })
        .await
}
