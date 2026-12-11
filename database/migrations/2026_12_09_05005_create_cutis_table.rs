use laravel::db::Transaction;

/// Pengajuan cuti pegawai; baris baru selalu berstatus `menunggu`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cutis", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .references("users")
                .cascade_on_delete();
            table.date("mulai");
            table.date("selesai");
            table.string("jenis").length(60);
            table.string("status").length(30).default("menunggu");
            table.timestamps();
            table.index("mulai");
        })
        .await
}
