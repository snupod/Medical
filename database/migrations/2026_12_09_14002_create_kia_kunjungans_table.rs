use laravel::db::Transaction;

/// Kunjungan ANC/PNC/bayi/balita pada satu register KIA.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kia_kunjungans", |table| {
            table.id();
            table
                .foreign_id("register_id")
                .references("kia_registers")
                .cascade_on_delete();
            table.date("tanggal");
            table.string("jenis").length(20);
            table.double("bb").nullable();
            table.double("tb").nullable();
            table.string("tensi").length(20).nullable();
            table.integer("djj").nullable();
            table.text("keluhan").nullable();
            table.string("tindakan").length(255).nullable();
            table.timestamps();

            table.index(["register_id", "tanggal"]);
        })
        .await
}
