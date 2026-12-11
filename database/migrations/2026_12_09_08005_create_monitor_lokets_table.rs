use laravel::db::Transaction;

/// Loket tampilan monitor antrian (A, B, Loket 1, dst) menurut kategorinya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("monitor_lokets", |table| {
            table.id();
            table.string("nama");
            table.enumeration("kategori", ["pendaftaran", "perawat", "dokter"]);
            table.foreign_id("poli_id").nullable().references("polis").null_on_delete();
            table.foreign_id("dokter_id").nullable().references("dokters").null_on_delete();
            table.boolean("is_active").default(true);
            table.integer("urutan").default(0);
            table.timestamps();

            table.index("kategori");
        })
        .await
}
