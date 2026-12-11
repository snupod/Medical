use laravel::db::Transaction;

/// Stok terbuka (open stock): obat/BHP yang sudah dibuka beserta volumenya. Lama `volume` dan
/// `ukuran` varchar serta `tanggal_kadaluarsa` teks; menjadi decimal/tanggal, tercatat di
/// `PERUBAHAN`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stok_terbukas", |table| {
            table.id();
            table.string("kode_obat");
            table.string("nama_obat");
            table.decimal("volume", 12, 2).default(0.0);
            table.string("satuan");
            table.decimal("ukuran", 12, 2).default(0.0);
            table.date("tanggal_kadaluarsa");
            table.timestamps();

            table.index(["kode_obat"]);
        })
        .await
}
