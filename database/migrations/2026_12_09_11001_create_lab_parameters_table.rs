use laravel::db::Transaction;

/// Master parameter laboratorium; kodenya unik seperti aplikasi lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lab_parameters", |table| {
            table.id();
            table.string("kode").length(50).unique();
            table.string("nama").length(150);
            table.string("satuan").length(50).nullable();
            // Kode LOINC untuk interoperabilitas FHIR.
            table.string("loinc").length(50).nullable();
            // Metode pemeriksaan, mis. GDS, enzymatic.
            table.string("metode").length(100).nullable();
            // Parameter nonnumerik tidak memiliki rentang rujukan numerik.
            table.boolean("numerik").default(true);
            table.boolean("aktif").default(true);
            table.small_integer("urutan").default(0);
            table.timestamps();

            table.index("aktif");
        })
        .await
}
