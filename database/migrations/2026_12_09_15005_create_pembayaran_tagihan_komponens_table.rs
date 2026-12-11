use laravel::db::Transaction;

/// Komponen kategori pendanaan satu tagihan (16 kategori JKN); keperawatan adalah kategori
/// tersendiri, bukan residu.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembayaran_tagihan_komponens", |table| {
            table.id();
            table
                .foreign_id("pembayaran_tagihan_id")
                .references("pembayaran_tagihans")
                .cascade_on_delete();
            table.string("kategori").length(40);
            table.decimal("total", 14, 2).default(0.0);
            table
                .unique(["pembayaran_tagihan_id", "kategori"])
                .name("tagihan_komponen_kategori_uq");
        })
        .await
}
