use laravel::db::Transaction;

/// Pemeriksaan kesehatan lingkungan (air, jamban, limbah, vektor).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kesling_pemeriksaans", |table| {
            table.id();
            table.string("jenis").length(20);
            table.string("lokasi").length(150);
            table.date("tanggal");
            table.string("hasil").length(20);
            table.text("tindak_lanjut").nullable();
            table.string("petugas").length(100).nullable();
            table
                .foreign_id("petugas_id")
                .nullable()
                .references("staff")
                .null_on_delete();
            table.timestamps();

            table.index(["jenis", "tanggal"]);
        })
        .await
}
