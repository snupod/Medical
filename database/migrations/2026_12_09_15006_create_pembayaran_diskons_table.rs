use laravel::db::Transaction;

/// Diskon pada tagihan: umum, administrasi, dokter, sarana, atau paramedis; diskon dokter wajib
/// menyebut dokter yang menyetujui.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembayaran_diskons", |table| {
            table.id();
            table.foreign_id("pembayaran_tagihan_id").references("pembayaran_tagihans").cascade_on_delete();
            table.string("jenis").length(20);
            table.foreign_id("dokter_id").nullable().references("dokters").null_on_delete();
            table.decimal("total", 14, 2);
            table.text("alasan");
            table.foreign_id("petugas").nullable().references("users").null_on_delete();
            table.timestamps();
            table.index(["pembayaran_tagihan_id"]);
        })
        .await
}
