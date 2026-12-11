use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pelayanan_rujukan", |table| {
            table.id();
            table.string("nomor_rm");
            table.string("nomor_register");
            table.string("penjamin").nullable();
            table.date("tanggal_rujukan").nullable();
            // Stempel audit (lama `user_input_id`/`user_input_name`).
            table.string("user_input_id").nullable();
            table.string("user_input_name").nullable();
            table.timestamps();

            table.index("nomor_rm");
            table.index("nomor_register");
        })
        .await
}
