use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rawat_inap_ruangans", |table| {
            table.id();
            table.string("kode").length(30).unique();
            table.string("nama").length(191);
            // Intensive | High Dependency | Intermediate | Reguler | Isolation |
            // Nursery | NICU | PICU
            table.string("jenis_ruang").length(30);
            table.integer("kelas").nullable();
            table.boolean("aktif").default(true);
            table.timestamps();

            table.index("jenis_ruang");
        })
        .await
}
