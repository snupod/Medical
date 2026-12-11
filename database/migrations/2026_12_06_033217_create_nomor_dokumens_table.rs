use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("nomor_dokumens", |table| {
            table.id();
            table.string("jenis").length(40);
            table.date("tanggal");
            table.big_integer("urut").unsigned().default(0);

            table.unique(["jenis", "tanggal"]).name("nomor_dokumen_jenis_tanggal_uq");
        })
        .await
}
