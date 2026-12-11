use laravel::db::Transaction;

/// Grouping INA-CBG per kunjungan: tarif katalog dikurangi total tagihan menjadi tanggungan
/// pasien; idempoten atas kunjungan + kode + kelas + jenis.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("inacbg_groupings", |table| {
            table.id();
            table
                .foreign_id("pendaftaran_id")
                .references("pendaftarans")
                .cascade_on_delete();
            table
                .foreign_id("pembayaran_tagihan_id")
                .nullable()
                .references("pembayaran_tagihans")
                .null_on_delete();
            table.string("inacbg").length(50);
            table.string("regional").length(10);
            table.integer("kelas_rawat").unsigned();
            table.integer("jenis_pelayanan").unsigned();
            table.decimal("tarif_inacbg", 14, 2);
            table.decimal("total_tagihan", 14, 2);
            table.decimal("sisa_pasien", 14, 2).default(0.0);
            table.json("komponen");
            table.string("status").length(20).default("draf");
            table
                .foreign_id("grouping_oleh")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
            table
                .unique(["pendaftaran_id", "inacbg", "kelas_rawat", "jenis_pelayanan"])
                .name("inacbg_grouping_kunci_uq");
        })
        .await
}
