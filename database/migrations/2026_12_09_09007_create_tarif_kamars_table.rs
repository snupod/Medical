use laravel::db::Transaction;

/// Tarif kamar per hari per pasangan [nama_ruang, kelas]; disimpan idempoten.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tarif_kamars", |table| {
            table.id();
            table.foreign_id("ruang_id").nullable().references("rawat_inap_ruangans").null_on_delete();
            table.string("kode_kamar").length(30).nullable();
            table.string("nama_ruang").length(100);
            table.string("kelas").length(10);
            table.decimal("tarif_per_hari", 14, 2);
            table.boolean("aktif").default(true);
            table.timestamps();

            table.unique(["nama_ruang", "kelas"]);
        })
        .await
}
