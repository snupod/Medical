use laravel::db::Transaction;

/// Acuan tumbuh median berat dan tinggi badan per bulan usia, terpisah menurut jenis kelamin.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gizi_acuans", |table| {
            table.id();
            table.integer("bulan").unique();
            table.float("bb_median_l");
            table.float("bb_median_p");
            table.float("tb_median_l");
            table.float("tb_median_p");
            table.timestamps();
        })
        .await
}
