use laravel::db::Transaction;

/// Klaim JKN satu SEP beserta empat basis biaya untuk penelusuran selisih.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bpjs_klaims", |table| {
            table.id();
            table.string("no_sep").length(30).unique();
            table.string("no_fpk").length(30).nullable();
            table.string("no_kartu").length(20).nullable();
            table.string("nama_peserta").length(191).nullable();
            table.string("no_rm").length(30).nullable();
            table.integer("kelas_rawat").unsigned().nullable();
            table.string("poli").length(30).nullable();
            table.string("tgl_sep").length(20).nullable();
            table.string("tgl_pulang").length(20).nullable();
            table.string("jenis_pelayanan").length(20).nullable();
            table.string("inacbg_kode").length(50).nullable();
            table.string("inacbg_nama").length(191).nullable();
            table.decimal("biaya_pengajuan", 14, 2).default(0.0);
            table.decimal("biaya_setujui", 14, 2).default(0.0);
            table.decimal("biaya_tarif_grouper", 14, 2).default(0.0);
            table.decimal("biaya_tarif_rs", 14, 2).default(0.0);
            table.decimal("biaya_topup", 14, 2).default(0.0);
            table.integer("status").unsigned().default(1);
            table.foreign_id("oleh").nullable().references("users").null_on_delete();
            table.timestamps();
            table.index(["status"]);
            table.index(["tgl_sep"]);
        })
        .await
}
