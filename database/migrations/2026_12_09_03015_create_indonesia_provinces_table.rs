use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("indonesia_provinces", |table| {
            table.id();
            table.char("code").length(2).unique();
            table.string("name");
            table.text("meta").nullable();
            table.timestamps();
        })
        .await
}
