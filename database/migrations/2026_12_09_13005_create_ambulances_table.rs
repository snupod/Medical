use laravel::db::Transaction;

/// Armada ambulance beserta status dan tarif per km. `supir_id` merujuk pegawai seperti
/// `tambah_supir_ambulance` aplikasi lama; teks `supir` tetap sebagai snapshot.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ambulances", |table| {
            table.id();
            table
                .foreign_id("supir_id")
                .nullable()
                .references("staff")
                .null_on_delete();
            table.string("nopol").length(15).unique();
            table.string("supir").length(120).nullable();
            table.string("status").length(20).default("siaga");
            table.decimal("tarif_per_km", 12, 2).default(0.0);
            table.timestamps();
        })
        .await
}
