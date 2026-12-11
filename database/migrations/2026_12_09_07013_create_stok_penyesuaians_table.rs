use laravel::db::Transaction;

/// Jejak penyesuaian stok (opname atau koreksi manual) keempat tabel stok.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stok_penyesuaians", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode_obat");
            table.string("nama_obat");
            // Lama bertipe teks karena diisi dari penjumlahan campuran.
            table.string("qty_sebelum");
            table.string("qty_mutasi");
            table.string("qty_sesudah");
            table.string("jenis_penyesuaian");
            table.string("jenis_gudang").nullable();
            table.string("alasan");
            table.string("user_input_name");
            table.timestamps();
        })
        .await
}
