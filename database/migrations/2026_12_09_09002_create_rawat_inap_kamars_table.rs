use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rawat_inap_kamars", |table| {
            table.id();
            table
                .foreign_id("rawat_inap_ruangan_id")
                .references("rawat_inap_ruangans")
                .cascade_on_delete();
            table.string("nama_kamar").length(50);
            table.integer("kelas");
            table.timestamps();

            table.index(["rawat_inap_ruangan_id", "kelas"]);
        })
        .await
}
