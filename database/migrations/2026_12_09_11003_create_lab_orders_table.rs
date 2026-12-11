use laravel::db::Transaction;

/// Order laboratorium. `dokter_id` tanpa kunci asing sama seperti aplikasi lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lab_orders", |table| {
            table.id();
            // Format `12` + kode ruang + `yymmdd` + nomor urut 4 digit, maksimal 21 karakter.
            table.string("nomor").length(21).unique();
            table.foreign_id("pendaftaran_id").constrained();
            table.foreign_id("pasien_id").constrained();
            table.integer("dokter_id").nullable();
            table.timestamp("tanggal");
            // CITO: order yang harus diproses segera.
            table.boolean("cito").default(false);
            table.string("icd10").length(20).nullable();
            table.text("catatan").nullable();
            table
                .enumeration("status", ["draft", "dikirim", "sedang_diproses", "selesai", "dibatalkan"])
                .default("draft");
            table.integer("dibuat_oleh").nullable();
            table.integer("diperbarui_oleh").nullable();
            table.timestamps();

            table.index(["pendaftaran_id", "status"]);
            table.index("tanggal");
        })
        .await
}
