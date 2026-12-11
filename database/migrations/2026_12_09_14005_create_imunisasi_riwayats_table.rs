use laravel::db::Transaction;

/// Riwayat pemberian vaksin; satu dosis (pasien + vaksin + dosis) hanya tercatat sekali.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("imunisasi_riwayats", |table| {
            table.id();
            table.integer("pasien_id").index();
            table.string("nama_pasien").length(150).nullable();
            table.string("no_rm").length(30).nullable();
            table
                .foreign_id("jadwal_id")
                .nullable()
                .references("imunisasi_jadwals")
                .null_on_delete();
            table.string("vaksin").length(40);
            table.integer("dosis_ke").default(1);
            table.date("tanggal");
            table.integer("usia_bulan").nullable();
            table.string("merk").length(100).nullable();
            table.string("no_batch").length(50).nullable();
            table.string("tempat").length(100).nullable();
            table.string("petugas").length(100).nullable();
            table
                .foreign_id("petugas_id")
                .nullable()
                .references("staff")
                .null_on_delete();
            table.text("reaksi").nullable();
            table.timestamps();

            table.index(["pasien_id", "tanggal"]);
            table.unique(["pasien_id", "vaksin", "dosis_ke"]);
        })
        .await
}
