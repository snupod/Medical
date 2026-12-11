use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permintaan_cetak", |table| {
            table.id();
            table.string("no_rawat");
            table.string("nomor_rm").nullable();
            table.string("jenis_permintaan");
            table.json("detail_permintaan").nullable();
            table.string("judul").nullable();
            table.text("keterangan").nullable();
            // 'draft', 'printed', atau 'cancelled'.
            table.string("status").default("draft");
            table.timestamp("tanggal_cetak").nullable();
            table.string("created_by").nullable();
            table.string("printed_by").nullable();
            table.timestamps();

            table.index(["no_rawat", "jenis_permintaan"]);
            table.index("status");
        })
        .await
}
