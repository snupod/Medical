use laravel::db::Transaction;

/// Baris prabayar faktur apotek: obat yang menunggu pembayaran kasir. Nominal lama berupa teks
/// (`harga`, `qty`, `total`, `tanggal`); menjadi angka/tanggal, tercatat di `PERUBAHAN`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apotek_prebayars", |table| {
            table.id();
            table.string("kode_faktur");
            table.string("no_rm");
            table.string("nama");
            table.date("tanggal");
            table.string("nama_obat_alkes");
            table.string("kode_obat_alkes");
            table.decimal("harga", 14, 2).default(0.0);
            table.decimal("qty", 14, 2).default(0.0);
            table.decimal("total", 14, 2).default(0.0);
            table.timestamps();

            table.index(["kode_faktur"]);
        })
        .await
}
