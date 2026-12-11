use laravel::db::Transaction;

/// Jadwal imunisasi IDAI: usia minimal per vaksin dan dosis.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("imunisasi_jadwals", |table| {
            table.id();
            table.string("vaksin").length(40);
            table.integer("dosis_ke");
            table.integer("usia_bulan_min");
            table.string("combo_grup").length(40).nullable();
            table.string("keterangan").length(255).nullable();
            table.timestamps();

            table.unique(["vaksin", "dosis_ke"]);
        })
        .await
}
