use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("indonesia_cities", |table| {
            table.id();
            table.char("code").length(4).unique();
            table.char("province_code").length(2);
            table.string("name");
            table.text("meta").nullable();
            table.timestamps();

            table.index("province_code");
        })
        .await
}
