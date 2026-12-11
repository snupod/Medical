use laravel::db::Transaction;

/// Register ibu KIA. Snapshot nama no. RM (`no_rm`) dari master pasien seperti migrasi snapshot
/// program aplikasi lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kia_registers", |table| {
            table.id();
            table.integer("pasien_id").index();
            table.string("no_rm").length(30).nullable();
            table.string("nama_ibu").length(150);
            table.date("hpht").nullable();
            table.date("hpl").nullable();
            table.string("status").length(20).default("hamil");
            table.string("risiko").length(20).default("rendah");
            table.timestamps();
        })
        .await
}
