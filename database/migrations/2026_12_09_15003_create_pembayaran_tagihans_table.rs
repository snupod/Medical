use laravel::db::Transaction;

/// Tagihan pasien pola SIMGOS: satu nomor per tanggal dengan urut, total bersih
/// komponen - potongan + ppn + pembulatan, dan kunci yang menutup rinciannya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pembayaran_tagihans", |table| {
            table.id();
            table.string("nomor").length(20).unique();
            table.timestamp("tanggal");
            table.integer("jenis").unsigned().default(1);
            table.decimal("pembulatan", 12, 2).default(0.0);
            table.decimal("potongan", 14, 2).default(0.0);
            table.decimal("ppn", 14, 2).default(0.0);
            table.decimal("total", 14, 2).default(0.0);
            table.boolean("terkunci").default(false);
            table.foreign_id("dikunci_oleh").nullable().references("users").null_on_delete();
            table.timestamp("dikunci_pada").nullable();
            table.timestamps();
            table.index(["terkunci"]);
        })
        .await
}
