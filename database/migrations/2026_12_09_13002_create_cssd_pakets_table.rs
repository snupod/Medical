use laravel::db::Transaction;

/// Paket instrumen CSSD beserta posisinya pada alur kotor → cuci → steril → distribusi.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cssd_pakets", |table| {
            table.id();
            table.string("nama_paket").length(120);
            table.string("jenis").length(40).nullable();
            table.string("status").length(20).default("kotor");
            table.date("tanggal_status").nullable();
            table.string("catatan").nullable();
            table.timestamps();

            table.index(["status"]);
        })
        .await
}
