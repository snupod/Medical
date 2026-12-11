use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("set_bpjs", |table| {
            table.id();
            // Nama kolom aplikasi lama ditulis dengan huruf kapital; diseragamkan menjadi huruf kecil.
            table.string("kpfk");
            table.string("consid");
            table.string("username");
            table.string("password");
            table.string("secret_key");
            table.string("user_key");
            table.string("kedeputian_wilayah").nullable();
            table.string("kantor_cabang").nullable();
            table.string("user_mjkn").nullable();
            table.string("password_mjkn").nullable();
            table.timestamps();
        })
        .await
}
