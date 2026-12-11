use laravel::db::Transaction;

/// Master ICD-10: diagnosa beserta penanda perlu rujuknya (dipakai tanda `perlu_rujuk` SOAP
/// dokter).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("icd10s", |table| {
            table.id();
            table.string("kode").unique();
            table.string("nama");
            // YA | TIDAK, seperti nilai aplikasi lama.
            table.string("perlu_rujuk");
            table.timestamps();

            table.index("kode");
            table.index("nama");
        })
        .await
}
