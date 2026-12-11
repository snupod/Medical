use laravel::db::Transaction;

/// Laporan mingguan surveilans; satu baris per penyakit, tahun, dan minggu.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stp_laporans", |table| {
            table.id();
            table
                .foreign_id("penyakit_id")
                .references("stp_penyakits")
                .cascade_on_delete();
            table.integer("tahun");
            table.integer("minggu_ke");
            table.integer("suspek").default(0);
            table.integer("konfirmasi").default(0);
            table.boolean("klb").default(false);
            table.timestamps();

            table.unique(["penyakit_id", "tahun", "minggu_ke"]);
            table.index(["tahun", "minggu_ke"]);
        })
        .await
}
