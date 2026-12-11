use laravel::db::Transaction;

/// Katalog tarif INA-CBG; kombinasi ganda katalog resmi dimungkinkan, jadi pencari berupa indeks
/// biasa, bukan kunci unik (mengikuti keputusan aplikasi lama).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("inacbg_tarifs", |table| {
            table.id();
            table.string("inacbg").length(50);
            table.string("regional").length(10);
            table.string("kode_tarif").length(10).nullable();
            table.integer("kelas_rawat").unsigned().nullable();
            table.integer("jenis_pelayanan").unsigned().nullable();
            table.decimal("tarif_original", 14, 2).nullable();
            table.decimal("tarif", 14, 2);
            table.timestamps();
            table.index(["inacbg"]);
            table.index(["regional"]);
            table.index(["inacbg", "regional", "kelas_rawat", "jenis_pelayanan"]);
        })
        .await
}
