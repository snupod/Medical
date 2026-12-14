use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_permissions", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("permission_id").constrained().cascade_on_delete();
            table.boolean("diizinkan").default(true);

            table.primary(["user_id", "permission_id"]);
            table.index(["permission_id"]);
        })
        .await
}
