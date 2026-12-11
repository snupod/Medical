use laravel::db::Transaction;

/// Jadwal fraksi penyinaran radioterapi per pasien; nomor fraksi dijaga berurutan pada lapisan layanan.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("radioterapi_jadwals", |table| {
            table.id();
            table.integer("pasien_id").index();
            table.string("nama_pasien").length(191).nullable();
            table.string("no_rm").length(30).nullable();
            table.date("tanggal");
            table.integer("fraksi_ke");
            table.double("dosis_gray");
            table.string("jenis").length(30).default("eksternal");
            table.string("status").length(20).default("terjadwal");
            table.text("catatan").nullable();
            table.timestamps();

            table.index(["pasien_id", "tanggal"]);
        })
        .await
}
