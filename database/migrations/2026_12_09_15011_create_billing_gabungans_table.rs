use laravel::db::Transaction;

/// Gabungan billing rawat inap: akomodasi + visite + tindakan + obat.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("billing_gabungans", |table| {
            table.id();
            table.foreign_id("pendaftaran_id").references("pendaftarans").cascade_on_delete();
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.date("tanggal_masuk");
            table.date("tanggal_keluar").nullable();
            table.foreign_id("ruang_id").nullable().references("rawat_inap_ruangans").null_on_delete();
            table.string("nama_ruang").length(100).nullable();
            table.string("kelas").length(10).nullable();
            table.decimal("total_akomodasi", 14, 2).default(0.0);
            table.decimal("total_visite", 14, 2).default(0.0);
            table.decimal("total_tindakan", 14, 2).default(0.0);
            table.decimal("total_obat", 14, 2).default(0.0);
            table.decimal("total", 14, 2).default(0.0);
            table.string("status").length(20).default("draf");
            table.foreign_id("tagihan_id").nullable().references("pembayaran_tagihans").null_on_delete();
            table.foreign_id("dibuat_oleh").nullable().references("users").null_on_delete();
            table.timestamps();
            table.index(["pendaftaran_id"]);
        })
        .await
}
