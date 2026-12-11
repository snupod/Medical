use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("indonesia_villages", |table| {
            table.id();
            table.char("code").length(10).unique();
            table.char("district_code").length(7);
            table.string("name");
            table.text("meta").nullable();
            table.timestamps();

            table.index("district_code");
        })
        .await
}
