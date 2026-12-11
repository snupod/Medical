use laravel::db::Transaction;

/// Keluarga PIS-PK; unik per nomor kartu keluarga.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pis_pk_keluargas", |table| {
            table.id();
            table.string("no_kk").length(20).unique();
            table.text("alamat").nullable();
            table.integer("jml_anggota").default(0);
            table.timestamps();
        })
        .await
}
