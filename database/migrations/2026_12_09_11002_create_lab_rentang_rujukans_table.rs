use laravel::db::Transaction;

/// Rentang rujukan laboratorium per parameter, usia (bulan), dan jenis kelamin; nama index
/// ditulis eksplisit seperti lama karena nama otomatisnya melebihi batas 64 karakter MariaDB.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lab_rentang_rujukans", |table| {
            table.id();
            table.foreign_id("lab_parameter_id").constrained().cascade_on_delete();
            // null berarti berlaku untuk semua jenis kelamin.
            table.enumeration("jenis_kelamin", ["L", "P"]).nullable();
            // Batas rentang usia dalam bulan; null berarti tanpa batas sisi itu.
            table.small_integer("usia_min_bulan").nullable();
            table.small_integer("usia_max_bulan").nullable();
            // Rentang normal; null pada salah satu sisi berarti terbuka.
            table.decimal("nilai_min", 12, 4).nullable();
            table.decimal("nilai_max", 12, 4).nullable();
            // Ambang kritis, biasanya di luar rentang normal.
            table.decimal("nilai_min_kritis", 12, 4).nullable();
            table.decimal("nilai_max_kritis", 12, 4).nullable();
            table.text("catatan").nullable();
            table.boolean("aktif").default(true);
            // Penanda telaah kepala laboratorium; rentang belum terverifikasi tidak dipakai
            // menilai hasil.
            table.boolean("terverifikasi").default(false);
            table.foreign_id("terverifikasi_oleh").nullable();
            table.timestamp("terverifikasi_pada").nullable();
            table.timestamps();

            table
                .index(["lab_parameter_id", "jenis_kelamin", "usia_min_bulan", "usia_max_bulan"])
                .name("lab_rentang_rujukan_idx");
            table.index("terverifikasi").name("lab_rentang_rujukan_verif_idx");
        })
        .await
}
