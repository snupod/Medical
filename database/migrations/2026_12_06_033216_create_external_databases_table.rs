use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("external_databases", |table| {
            table.id();
            table.string("name");
            table.string("host").default("127.0.0.1");
            table.string("database");
            table.string("username");
            table.string("password");
            table.integer("port").default(3306);
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await
}
