use laravel::db::Transaction;

/// Penitipan jenazah sampai serah terima atau pemakaman. Identitas pasien disambungkan ke master
/// seperti `tambah_pasien_ruang_jenazahs` aplikasi lama.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("jenazahs", |table| {
            table.id();
            table
                .foreign_id("pasien_id")
                .nullable()
                .references("pasiens")
                .null_on_delete();
            table
                .foreign_id("ruang_id")
                .nullable()
                .references("rawat_inap_ruangans")
                .null_on_delete();
            table.string("nama").length(150);
            table.string("no_rm").length(20).nullable();
            table.date_time("tanggal_masuk");
            table.date_time("tanggal_keluar").nullable();
            table.string("status").length(20).default("dititip");
            table.string("penanggung_jawab").length(150).nullable();
            table.timestamps();

            table.index(["status"]);
        })
        .await
}
