use laravel::db::Transaction;

/// Stok obat/alkes klinik per kedatangan.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stok_obat_klinik", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_obat_alkes");
            table.string("nama_obat_alkes");
            table.string("nomor_seri").nullable();
            // Lama `qty` bertipe teks; dipertahankan agar pembacaan lamanya tetap pas.
            table.string("qty");
            table.string("tanggal_terima_obat");
            table.string("expired").nullable();
            table.timestamps();
            table.index("kode_obat_alkes");
        })
        .await
}
