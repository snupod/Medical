use laravel::db::Transaction;

/// Penghubung tagihan ke kunjungan: satu tagihan dapat menaungi beberapa pendaftaran.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembayaran_tagihan_pendaftarans", |table| {
            table.id();
            table
                .foreign_id("pembayaran_tagihan_id")
                .references("pembayaran_tagihans")
                .cascade_on_delete();
            table
                .foreign_id("pendaftaran_id")
                .references("pendaftarans")
                .cascade_on_delete();
            table
                .unique(["pembayaran_tagihan_id", "pendaftaran_id"])
                .name("tagihan_pendaftaran_uq");
        })
        .await
}
