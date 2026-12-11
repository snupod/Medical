use laravel::db::Transaction;

/// Piutang pasien: hanya piutang terbuka menerima angsuran; lunas otomatis menjadi selesai.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembayaran_piutangs", |table| {
            table.id();
            table.string("nomor").length(30).unique();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.foreign_id("pembayaran_tagihan_id").nullable().references("pembayaran_tagihans").null_on_delete();
            table.decimal("total", 14, 2);
            table.decimal("terbayar", 14, 2).default(0.0);
            table.string("status").length(20).default("terbuka");
            table.timestamp("tanggal");
            table.text("keterangan").nullable();
            table.foreign_id("buat_oleh").nullable().references("users").null_on_delete();
            table.timestamps();
            table.index(["status"]);
        })
        .await
}
