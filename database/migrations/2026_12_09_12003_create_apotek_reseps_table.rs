use laravel::db::Transaction;

/// Resep domain apotek yang dinormalisasi: episode asal (mis. pendaftaran), status draf/diverifikasi/dibatalkan.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apotek_reseps", |table| {
            table.id();
            table.string("episode_type").length(40);
            table
                .foreign_id("episode_id")
                .nullable()
                .references("pendaftarans")
                .null_on_delete();
            table
                .foreign_id("pasien_id")
                .nullable()
                .references("pasiens")
                .null_on_delete();
            table
                .foreign_id("pendaftaran_id")
                .nullable()
                .references("pendaftarans")
                .null_on_delete();
            table
                .foreign_id("dokter_id")
                .nullable()
                .references("dokters")
                .null_on_delete();
            table.date_time("tanggal");
            table.tiny_integer("formularium").default(3);
            table.string("status").length(30).default("draf");
            table
                .foreign_id("dibuat_oleh")
                .nullable()
                .references("users")
                .null_on_delete();
            table
                .foreign_id("diverifikasi_oleh")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("diverifikasi_pada").nullable();
            table.timestamps();

            table.index(["episode_type", "episode_id"]);
            table.index(["status"]);
        })
        .await
}
