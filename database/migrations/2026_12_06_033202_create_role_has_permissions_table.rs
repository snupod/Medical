use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("role_has_permissions", |table| {
            table.foreign_id("permission_id").constrained().cascade_on_delete();
            table.foreign_id("role_id").constrained().cascade_on_delete();

            table.primary(["permission_id", "role_id"]);
            table.index(["role_id"]);
        })
        .await
}
