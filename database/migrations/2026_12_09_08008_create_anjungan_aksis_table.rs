use laravel::db::Transaction;

/// Satu aksi pemanggilan kiosk anjungan mandiri (loket, poli, apotek, lab).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("anjungan_aksis", |table| {
            table.id();
            table.string("kode_panggil").length(60).unique();
            table.string("no_rm").length(20).nullable();
            table.string("nama_pasien").length(120).nullable();
            table.foreign_id("poli_id").nullable().references("polis").null_on_delete();
            // loket | poli | apotek | lab
            table.string("jenis").length(20);
            // menunggu | dipanggil | selesai | batal
            table.string("status").length(15).default("menunggu");
            table.string("antrian").length(40).nullable();
            table.date("tanggal");
            table.timestamp("waktu_dipanggil").nullable();
            table.timestamps();

            table.index(["tanggal", "status"]);
        })
        .await
}
