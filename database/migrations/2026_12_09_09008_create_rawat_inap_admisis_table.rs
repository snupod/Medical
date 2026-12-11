use laravel::db::Transaction;

/// Satu episode rawat inap: pasien menempati satu tempat tidur sejak masuk sampai keluar.
/// Satu tempat tidur hanya boleh punya satu admisi berstatus `dirawat` pada satu waktu.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rawat_inap_admisis", |table| {
            table.id();
            table
                .foreign_id("pendaftaran_id")
                .references("pendaftarans")
                .cascade_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.foreign_id("dokter_id").nullable().references("dokters").null_on_delete();
            table
                .foreign_id("rawat_inap_tempat_tidur_id")
                .nullable()
                .references("rawat_inap_tempat_tidurs")
                .null_on_delete();
            table.integer("kelas").nullable();
            table.timestamp("tanggal_masuk");
            table.timestamp("tanggal_keluar").nullable();
            // sembuh | membaik | belum_sembuh | rujuk |
            // pulang_atas_permintaan_sendiri | meninggal
            table.string("cara_keluar").length(30).nullable();
            table.string("kondisi_keluar").length(191).nullable();
            // dirawat | pulang
            table.string("status").length(20).default("dirawat");
            table.integer("dibuat_oleh").nullable();
            table.integer("dipulangkan_oleh").nullable();
            table.timestamps();

            table.index("status");
            table.index("tanggal_masuk");
            table.index("tanggal_keluar");
        })
        .await
}
