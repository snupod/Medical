use laravel::db::Transaction;

/// Depo farmasi berdiri sendiri. `ruang_id` merujuk ruang rawat inap seperti lama; kolom teks
/// `ruang` tetap sebagai snapshot nama ruangnya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("depo_farmasis", |table| {
            table.id();
            table
                .foreign_id("ruang_id")
                .nullable()
                .references("rawat_inap_ruangans")
                .null_on_delete();
            table.string("kode").length(20).unique();
            table.string("nama").length(120);
            table.string("ruang").length(100).nullable();
            table.boolean("aktif").default(true);
            table.timestamps();
        })
        .await
}
