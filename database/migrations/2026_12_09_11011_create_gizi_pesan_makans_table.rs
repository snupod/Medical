use laravel::db::Transaction;

/// Pesanan makan pasien. Kolom teks `pasien` adalah nama manual untuk pesanan tanpa data pasien
/// lokal; `pasien_id` menghubungkannya ke data pasien bila ada.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gizi_pesan_makans", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("nomor_register").length(60).nullable();
            table.string("pasien").length(150).nullable();
            table.foreign_id("pasien_id").nullable().constrained().null_on_delete();
            table.date("tanggal");
            table
                .foreign_id("menu_id")
                .nullable()
                .references("gizi_menu_makans")
                .null_on_delete();
            table.string("label").length(120).nullable();
            table.integer("jumlah").default(1);
            table.string("catatan").nullable();
            table.timestamps();

            table.index("tanggal");
        })
        .await
}
