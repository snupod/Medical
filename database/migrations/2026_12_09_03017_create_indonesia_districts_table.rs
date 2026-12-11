use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("indonesia_districts", |table| {
            table.id();
            table.char("code").length(7).unique();
            table.char("city_code").length(4);
            table.string("name");
            table.text("meta").nullable();
            table.timestamps();

            table.index("city_code");
        })
        .await
}
