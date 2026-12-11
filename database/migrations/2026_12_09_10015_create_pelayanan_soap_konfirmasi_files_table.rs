use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_soap_konfirmasi_files", |table| {
            table.id();
            // Kunci ke `pelayanan_soap_konfirmasi`; lama tanpa kunci asing (lihat `PERUBAHAN`).
            table.integer("konfirmasi_id");
            table.string("original_name");
            // Jalur pada disk `public`, tanpa awalan `public/` (sajikan lewat `/storage/`).
            table.string("stored_path");
            table.string("mime_type").nullable();
            table.integer("size_kb").nullable();
            table.text("description").nullable();
            table.timestamps();

            table.index("konfirmasi_id");
        })
        .await
}
