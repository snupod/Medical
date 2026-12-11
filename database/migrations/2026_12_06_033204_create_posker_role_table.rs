use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posker_role", |table| {
            table.foreign_id("posker_id").constrained().cascade_on_delete();
            table.foreign_id("role_id").constrained().cascade_on_delete();

            table.primary(["posker_id", "role_id"]);
            table.index(["role_id"]);
        })
        .await
}
