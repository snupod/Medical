use laravel::db::Transaction;

/// Riwayat perpindahan lokasi aset.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("akun_aset_pindahs", |table| {
            table.id();
            table
                .foreign_id("aset_id")
                .references("akun_aset_inventaris")
                .cascade_on_delete();
            table.string("lokasi_baru").length(120);
            table.date("tanggal");
            table.string("catatan").nullable();
            table.timestamps();
        })
        .await
}
