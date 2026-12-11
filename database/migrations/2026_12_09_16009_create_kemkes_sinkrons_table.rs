use laravel::db::Transaction;

/// Antrean sinkronisasi Satu Sehat per resource: idempoten atas resource + kunci lokal.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kemkes_sinkrons", |table| {
            table.id();
            table.string("resource").length(40);
            table.string("kunci_lokal").length(191);
            table.string("ref_id").length(50).nullable();
            table.string("status_request").length(20).default("menunggu");
            table.json("payload").nullable();
            table.json("respons").nullable();
            table.integer("kode_http").unsigned().nullable();
            table.timestamp("kirim_pada").nullable();
            table.integer("percobaan").unsigned().default(0);
            table.timestamps();
            table.unique(["resource", "kunci_lokal"]);
            table.index(["status_request", "resource"]);
        })
        .await
}
