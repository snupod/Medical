use laravel::db::Transaction;

/// SEP BPJS: surat eligibilitas peserta untuk ranap dan rajal; status alur
/// draf/terbit/hapus, status bridging menunggu/terkirim/sukses/gagal.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bpjs_seps", |table| {
            table.id();
            table.string("no_sep").length(20).unique();
            table.string("no_kartu").length(16);
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.foreign_id("pendaftaran_id").nullable().references("pendaftarans").null_on_delete();
            table.string("no_rm").length(20).nullable();
            table.string("nama_pasien").length(150);
            table.date("tanggal_sep");
            table.string("jenis_pelayanan").length(10);
            table.string("kelas_rawat").length(10).nullable();
            table.string("kode_diagnosa").length(10).nullable();
            table.string("kode_poli").length(10).nullable();
            table.string("kode_dokter").length(20).nullable();
            table.string("no_rujukan").length(40).nullable();
            table.string("ppk_rujukan").length(20).nullable();
            table.date("tgl_rujukan").nullable();
            table.string("asal_rujukan").length(1).default("1");
            table.string("status").length(20).default("draf");
            table.string("status_bridging").length(20).default("menunggu");
            table.text("catatan").nullable();
            table.foreign_id("dibuat_oleh").nullable().references("users").null_on_delete();
            table.timestamps();
            table.index(["no_kartu"]);
            table.index(["tanggal_sep"]);
            table.index(["pendaftaran_id"]);
        })
        .await
}
