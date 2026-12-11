use laravel::db::Transaction;

/// Jadwal praktik residen per unit dan tanggal; bentrok ditolak lewat kunci uniknya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("residensi_jadwals", |table| {
            table.id();
            table.big_integer("residen_id").unsigned().index();
            table.big_integer("pembimbing_id").unsigned().nullable().index();
            table.string("unit").length(100);
            table.date("tanggal");
            table.string("status").length(20).default("terjadwal");
            table.timestamps();
            table.unique(["residen_id", "tanggal", "unit"]);
        })
        .await
}
