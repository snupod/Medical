use laravel::db::Transaction;

/// Transaksi kasir satu faktur. Nominal yang lama tersimpan sebagai teks menjadi desimal dan
/// tanggal menjadi tanggal; identitas pasien menjadi kunci asing (lihat `tests/paritas_skema.rs`).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kasirs", |table| {
            table.id();
            table.string("kode_faktur").length(40);
            table.string("no_rawat").length(40).nullable();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.string("no_rm").length(20);
            table.string("nama").length(150);
            table.string("sex").length(10).nullable();
            table.string("usia").length(20).nullable();
            table.string("alamat").length(255).nullable();
            table.foreign_id("poli_id").nullable().references("polis").null_on_delete();
            table.string("poli").length(100);
            table.foreign_id("dokter_id").nullable().references("dokters").null_on_delete();
            table.string("dokter").length(150).nullable();
            table.string("jenis_perawatan").length(100);
            table.foreign_id("penjamin_id").nullable().references("penjamins").null_on_delete();
            table.string("penjamin").length(100);
            table.date("tanggal");
            table.decimal("sub_total", 14, 2).default(0.0);
            table.decimal("potongan_harga", 14, 2).default(0.0);
            table.decimal("administrasi", 14, 2).default(0.0);
            table.decimal("materai", 14, 2).default(0.0);
            table.decimal("total", 14, 2).default(0.0);
            table.decimal("kembalian", 14, 2).default(0.0);
            table.string("payment_method_1").length(50).nullable();
            table.decimal("payment_nominal_1", 14, 2).nullable();
            table.string("payment_type_1").length(50).nullable();
            table.string("payment_ref_1").length(100).nullable();
            table.string("payment_method_2").length(50).nullable();
            table.decimal("payment_nominal_2", 14, 2).nullable();
            table.string("payment_type_2").length(50).nullable();
            table.string("payment_ref_2").length(100).nullable();
            table.string("payment_method_3").length(50).nullable();
            table.decimal("payment_nominal_3", 14, 2).nullable();
            table.string("payment_type_3").length(50).nullable();
            table.string("payment_ref_3").length(100).nullable();
            table.timestamps();
            table.index(["kode_faktur"]);
            table.index(["tanggal"]);
        })
        .await
}
