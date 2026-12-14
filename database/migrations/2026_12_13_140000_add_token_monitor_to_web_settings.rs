use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("web_settings", |table| {
            table.string("token_monitor").length(64).nullable();
        })
        .await
}
