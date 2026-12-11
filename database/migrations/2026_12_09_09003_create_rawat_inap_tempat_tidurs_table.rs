use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rawat_inap_tempat_tidurs", |table| {
            table.id();
            table
                .foreign_id("rawat_inap_kamar_id")
                .references("rawat_inap_kamars")
                .cascade_on_delete();
            table.string("nama_tempat_tidur").length(30);
            // kosong | terisi | perbaikan
            table.string("status").length(20).default("kosong");
            table.decimal("tarif_harian", 12, 2).nullable();
            table.timestamps();

            table.index("status");
        })
        .await
}
