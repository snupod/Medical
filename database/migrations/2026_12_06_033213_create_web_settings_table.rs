use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("web_settings", |table| {
            table.id();
            table.string("nama").nullable();
            table.text("alamat").nullable();
            table.string("profile_image").nullable();
            table.string("kode_klinik").nullable();
            table.string("kode_group_klinik").nullable();
            table.string("no_telp").nullable();
            table.string("video_youtube").length(500).nullable();
            table.boolean("is_bpjs_active").default(true);
            table.boolean("is_satusehat_active").default(true);
            table.boolean("is_gudangutama_active").default(true);
            table.timestamps();
        })
        .await
}
