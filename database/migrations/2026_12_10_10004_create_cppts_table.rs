use laravel::db::Transaction;

/// CPPT (Catatan Perkembangan Pasien Terintegrasi). Entri final terkunci; koreksi ditulis
/// sebagai entri baru yang merujuk entri lama, verifikasi milik DPJP.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cppts", |table| {
            table.id();
            table.foreign_id("pendaftaran_id").references("pendaftarans").cascade_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            // Profesional yang menulis entri.
            table.integer("oleh").nullable();
            // draf | final
            table.string("status").length(20).default("draf");
            table.text("subjektif").nullable();
            table.text("objektif").nullable();
            table.text("asesmen").nullable();
            table.text("rencana").nullable();
            // Koreksi merujuk entri lama agar riwayat tidak hilang.
            table.integer("mengoreksi_cppt_id").nullable();
            // Jejak verifikasi DPJP.
            table.integer("diverifikasi_oleh").nullable();
            table.timestamp("diverifikasi_pada").nullable();
            table.timestamps();

            table.index("pendaftaran_id");
            table.index("status");
            table.index("pasien_id");
        })
        .await
}
