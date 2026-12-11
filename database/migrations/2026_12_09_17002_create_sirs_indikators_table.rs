use laravel::db::Transaction;

/// Indikator hunian harian (BOR, ALOS, TOI, BTO): satu baris per tanggal.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sirs_indikators", |table| {
            table.id();
            table.date("tanggal").unique();
            table.integer("total_bed").default(0);
            table.integer("terisi").default(0);
            table.integer("masuk").default(0);
            table.integer("keluar").default(0);
            table.integer("mati").default(0);
            table.decimal("bor", 5, 2).nullable();
            table.decimal("alos", 5, 2).nullable();
            table.decimal("toi", 5, 2).nullable();
            table.decimal("bto", 5, 2).nullable();
            table.timestamps();
        })
        .await
}
