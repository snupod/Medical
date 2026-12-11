use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("setting_fasilitas", |table| {
            table.id();
            table.string("kode").length(20).unique();
            table.string("nama").length(150);
            // Aplikasi lama hanya mengizinkan tiga nilai, padahal JenisFasilitas punya lima (revisi R-10).
            table.enumeration("jenis", ["pratam", "utama", "rumah_sakit", "puskesmas", "mandiri"]);
            table.string("alamat").length(500).nullable();
            table.string("telepon").length(30).nullable();
            table.string("email").length(150).nullable();
            table.string("website").length(150).nullable();
            table.string("nib").length(50).nullable();
            table.string("kode_kemenkes").length(50).nullable();
            table.timestamp("aktif").nullable();
            table.timestamps();

            table.index(["jenis"]);
        })
        .await
}
