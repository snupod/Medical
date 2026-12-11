use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name");
            table.string("guard_name");
            table.timestamps();

            table.unique(["name", "guard_name"]);
        })
        .await
}
