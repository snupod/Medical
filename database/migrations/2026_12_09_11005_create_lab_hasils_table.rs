use laravel::db::Transaction;

/// Hasil laboratorium per parameter pada satu order; bendera dihitung server, bukan diterima dari
/// klien.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lab_hasils", |table| {
            table.id();
            table.foreign_id("lab_order_item_id").constrained().cascade_on_delete();
            table.foreign_id("lab_order_id").constrained().cascade_on_delete();
            table.foreign_id("lab_parameter_id").constrained();
            // Nilai disimpan ganda: teks untuk tampilan ("Negatif", "<0,01"), angka untuk
            // perhitungan bendera.
            table.string("nilai").length(250).nullable();
            table.decimal("nilai_numerik", 12, 4).nullable();
            table.string("satuan").length(50).nullable();
            table
                .enumeration(
                    "bendera",
                    ["rendah", "normal", "tinggi", "kritis_rendah", "kritis_tinggi"],
                )
                .default("normal");
            table.text("catatan").nullable();
            table.timestamp("tanggal_hasil").nullable();
            table.integer("dimasukan_oleh").nullable();
            table
                .enumeration("status", ["belum_ada", "belum_final", "sudah_final", "tidak_valid"])
                .default("belum_ada");
            table.integer("diverifikasi_oleh").nullable();
            table.timestamp("tanggal_verifikasi").nullable();
            table.timestamps();

            // Satu parameter satu baris hasil per order.
            table.unique(["lab_order_id", "lab_parameter_id"]).name("lab_hasil_order_parameter_unique");
            table.index("bendera");
            table.index("status");
        })
        .await
}
