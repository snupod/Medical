use laravel::db::Transaction;

/// Lisensi tenaga medis: STR, SIP, SP, SIK.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sdm_lisensis", |table| {
            table.id();
            table
                .foreign_id("dokter_id")
                .references("dokters")
                .cascade_on_delete();
            table.enumeration("jenis", ["str", "sip", "sp", "sik"]);
            table.string("nomor").length(100);
            table.string("penerbit").length(100).nullable();
            table.date("mulai").nullable();
            table.date("berakhir").nullable();
            table.text("catatan").nullable();
            table.timestamps();
            table.unique(["dokter_id", "jenis", "nomor"]);
            table.index(["jenis", "berakhir"]);
        })
        .await
}
