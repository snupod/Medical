use laravel::db::Transaction;

/// Restriksi variabel: formularium minimal, diagnosis ICD-10 yang diizinkan, dan DPJP yang boleh
/// meresepkan. Diagnosis dan DPJP disimpan sebagai daftar JSON kode.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apotek_restriksi_variabel", |table| {
            table.id();
            table.string("kode_barang").length(100);
            table.tiny_integer("formularium").nullable();
            table.json("diagnosis").nullable();
            table.json("dpjp").nullable();
            table.string("catatan").length(500).nullable();
            table.boolean("aktif").default(true);
            table.timestamps();

            table.index(["kode_barang"]);
        })
        .await
}
