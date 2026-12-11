use laravel::db::Transaction;

/// Virtual account tagihan: hanya VA terbit dapat dibayar, nominal wajib cocok persis.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembayaran_virtual_accounts", |table| {
            table.id();
            table.string("nomor").length(40).unique();
            table.foreign_id("pembayaran_tagihan_id").nullable().references("pembayaran_tagihans").null_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.string("akun").length(30);
            table.string("sub_akun").length(10).nullable();
            table.decimal("nominal", 14, 2);
            table.string("bank").length(40).nullable();
            table.string("status").length(20).default("terbit");
            table.timestamp("berakhir_pada").nullable();
            table.timestamp("dibayar_pada").nullable();
            table.decimal("dibayar_nominal", 14, 2).nullable();
            table.timestamps();
            table.index(["status"]);
        })
        .await
}
