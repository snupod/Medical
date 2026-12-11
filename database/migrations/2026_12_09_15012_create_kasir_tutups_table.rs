use laravel::db::Transaction;

/// Tutup kas harian: rekap transaksi beku per tanggal, kas awal, uang yang diharapkan,
/// jumlah fisik yang dihitung petugas, dan selisihnya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kasir_tutups", |table| {
            table.id();
            table.date("tanggal").unique();
            table.integer("jumlah_transaksi").unsigned().default(0);
            table.decimal("total_tagihan", 15, 2).default(0.0);
            table.decimal("tunai", 15, 2).default(0.0);
            table.decimal("non_tunai", 15, 2).default(0.0);
            table.decimal("kas_awal", 15, 2).default(0.0);
            table.decimal("kas_diharapkan", 15, 2).default(0.0);
            table.decimal("kas_aktual", 15, 2).nullable();
            table.decimal("selisih", 15, 2).nullable();
            table.string("catatan").length(191).nullable();
            table.foreign_id("ditutup_oleh").nullable().references("users").null_on_delete();
            table.timestamp("ditutup_pada").nullable();
            table.timestamps();
        })
        .await
}
