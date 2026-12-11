use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rawat_inap_permintaan_tempat_tidurs", |table| {
            table.id();
            table
                .foreign_id("rawat_inap_rencana_id")
                .nullable()
                .references("rawat_inap_rencanas")
                .name("permintaan_tempat_rencana_fk")
                .null_on_delete();
            table
                .foreign_id("pasien_id")
                .nullable()
                .references("pasiens")
                .null_on_delete();
            table.integer("kelas_direncanakan").nullable();
            table.integer("kelas_alternatif").nullable();
            table.integer("prioritas").default(1);
            // kosong | dipenuhi | batal
            table.string("status").length(20).default("kosong");
            table
                .foreign_id("tempat_tidur_id")
                .nullable()
                .references("rawat_inap_tempat_tidurs")
                .null_on_delete();
            table.integer("pemohon").nullable();
            table.timestamps();

            table.index(["status", "prioritas"]);
        })
        .await
}
