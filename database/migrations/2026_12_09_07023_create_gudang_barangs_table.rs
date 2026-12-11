use laravel::db::Transaction;

/// Master barang domain gudang (normalisasi); tanpa kolom stok.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gudang_barangs", |table| {
            table.id();
            table.string("kode").length(30).unique();
            table.string("nama").length(191);
            table.string("kategori").length(20).nullable();
            table.string("satuan").length(20).nullable();
            table.integer("formularium").nullable();
            table.boolean("klaim_terpisah").default(false);
            table.string("jenis_penggunaan").length(30).nullable();
            table.decimal("harga_beli_terkini", 12, 2).nullable();
            table.boolean("aktif").default(true);
            table.timestamps();
            table.index("kategori");
        })
        .await
}
