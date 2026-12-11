use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("modul", |table| {
            table.id();
            table.string("kode").length(50).unique();
            table.string("nama").length(100);
            table.string("deskripsi").length(500).nullable();
            table.boolean("wajib").default(false);
            table.tiny_integer("urutan").unsigned().default(0);
            table.timestamps();

            table.index(["urutan"]);
        })
        .await
}
