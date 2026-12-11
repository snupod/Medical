use laravel::db::Transaction;

/// Ledger pergerakan stok apotek: setiap perubahan menjadi baris yang tidak pernah diubah,
/// beserta `dibalik_oleh` agar pembalikan pengembalian stok tidak mungkin terjadi dua kali.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apotek_stok_mutasi", |table| {
            table.id();
            table.string("kode_obat").length(100);
            table.string("batch").length(100).nullable();
            table.string("expired").length(30).nullable();
            table.string("tipe").length(20);
            table.decimal("qty", 12, 4);
            table.string("satuan").length(30).nullable();
            table.decimal("qty_sebelum", 12, 4);
            table.decimal("qty_sesudah", 12, 4);
            table.string("referensi_tipe").length(50).nullable();
            // Rujukan asal bisa jenis apa pun ("apotek_resep:12", "apotek_faktur:5"), jadi tanpa
            // kunci asing; jenisnya tercatat pada `referensi_tipe`.
            table.integer("referensi_id").nullable();
            table.string("referensi_ref").length(100).nullable();
            table
                .foreign_id("dibalik_oleh")
                .nullable()
                .references("apotek_stok_mutasi")
                .null_on_delete();
            table.text("catatan").nullable();
            table
                .foreign_id("user_input")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();

            table.index(["kode_obat", "created_at"]);
            table.index(["referensi_tipe", "referensi_id"]);
            table.index(["dibalik_oleh"]);
        })
        .await
}
