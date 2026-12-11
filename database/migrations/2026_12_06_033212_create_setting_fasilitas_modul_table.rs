use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("setting_fasilitas_modul", |table| {
            table.id();
            table.foreign_id("setting_fasilitas_id").constrained().cascade_on_delete();
            // Nama tabelnya tunggal (`modul`), jadi tidak bisa disimpulkan dari nama kolom.
            table.foreign_id("modul_id").references("modul").cascade_on_delete();
            table.boolean("aktif").default(true);
            table.timestamps();

            table.unique(["setting_fasilitas_id", "modul_id"]);
            table.index(["setting_fasilitas_id", "aktif"]);
        })
        .await
}
