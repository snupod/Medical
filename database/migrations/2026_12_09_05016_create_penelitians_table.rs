use laravel::db::Transaction;

/// Usulan penelitian klinik; statusnya bergerak draft → berjalan → selesai.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("penelitians", |table| {
            table.id();
            table.string("judul").length(200);
            table.big_integer("ketua_id").unsigned().nullable().index();
            table.string("status").length(20).default("draft");
            table.date("tanggal_mulai").nullable();
            table.date("tanggal_selesai").nullable();
            table.text("catatan").nullable();
            table.timestamps();
        })
        .await
}
