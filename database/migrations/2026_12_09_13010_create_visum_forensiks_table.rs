use laravel::db::Transaction;

/// Surat visum forensik hidup/mati; nomor surat unik dan berstatus final terkunci.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("visum_forensiks", |table| {
            table.id();
            table.string("nama").length(150);
            table.string("no_identitas").length(50).nullable();
            table.date("tanggal");
            table.string("jenis").length(20);
            table.string("no_surat").length(40).unique();
            table.text("hasil").nullable();
            table
                .foreign_id("dokter_id")
                .nullable()
                .references("dokters")
                .null_on_delete();
            table.string("status").length(20).default("draf");
            table.timestamps();

            table.index(["status"]);
        })
        .await
}
