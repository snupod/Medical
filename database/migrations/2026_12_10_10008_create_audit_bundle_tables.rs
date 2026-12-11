use laravel::db::Transaction;

/// Audit bundle keselamatan pasien: definisi paket, butir pertanyaannya, dan hasil audit
/// dengan jawaban JSON serta skor dari server.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_bundles", |table| {
            table.id();
            table.string("nama").length(150);
            table.string("kode").length(40).unique();
            table.text("deskripsi").nullable();
            table.boolean("aktif").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("audit_bundle_items", |table| {
            table.id();
            table.foreign_id("audit_bundle_id").references("audit_bundles").cascade_on_delete();
            table.text("pertanyaan");
            table.tiny_integer("urutan").default(0);
            table.boolean("aktif").default(true);
            table.timestamps();

            table.index("audit_bundle_id");
        })
        .await?;

    tx.schema()
        .create("audit_bundle_hasils", |table| {
            table.id();
            table.foreign_id("audit_bundle_id").references("audit_bundles").cascade_on_delete();
            table.date("tanggal");
            // Bangsal/poli/unit tempat audit dijalankan.
            table.string("lokasi").length(120).nullable();
            table.string("nomor_register").length(60).nullable();
            // Larik jawaban [{item_id, ya, tidak_aplikabel}].
            table.json("jawaban");
            table.tiny_integer("skor_persen");
            table.text("catatan").nullable();
            table.integer("petugas_id").nullable();
            table.timestamps();

            table.index(["audit_bundle_id", "tanggal"]).name("audit_bundle_hasil_pangkal_idx");
        })
        .await
}
