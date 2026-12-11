use laravel::db::Transaction;

/// Antrean penerima organ; pencocokan FIFO per organ dan golongan darah.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("transplantasi_antrians", |table| {
            table.id();
            table.integer("pasien_id").index();
            table.string("nama_pasien").length(191).nullable();
            table.string("no_rm").length(30).nullable();
            table.string("organ").length(20);
            table.string("gol_darah").length(5).nullable();
            table.date("tanggal_daftar");
            table.string("status").length(20).default("menunggu");
            table.integer("prioritas").default(0);
            table.timestamps();

            table.index(["organ", "status"]);
        })
        .await
}
