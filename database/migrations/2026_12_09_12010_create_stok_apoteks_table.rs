use laravel::db::Transaction;

/// Stok apotek per batch. Lama `qty` varchar dan `expired` teks; menjadi decimal/tanggal,
/// tercatat di `PERUBAHAN`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stok_apoteks", |table| {
            table.id();
            table.string("kode_obat");
            table.string("nama_obat");
            table.decimal("qty", 12, 4).default(0.0);
            table.string("satuan");
            table.date("expired");
            table.string("user_input");
            table.timestamps();

            table.index(["kode_obat", "expired"]);
        })
        .await
}
