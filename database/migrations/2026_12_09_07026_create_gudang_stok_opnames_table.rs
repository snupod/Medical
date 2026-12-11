use laravel::db::Transaction;

/// Stok opname domain gudang dengan mesin keadaan batal, proses, final.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gudang_stok_opnames", |table| {
            table.id();
            table.string("ruang").length(60);
            // Tabel `rawat_inap_ruangans` milik modul lain belum ada di v2, jadi kunci asingnya
            // ditunda; nama kolom dan tipenya sama dengan lama.
            table.foreign_id("ruang_id").nullable();
            table.date("tanggal");
            table.string("status").length(20).default("proses");
            table.text("catatan").nullable();
            table.foreign_id("oleh").nullable();
            table.foreign_id("final_oleh").nullable();
            table.timestamp("final_pada").nullable();
            table.timestamps();
            table.index(["ruang", "tanggal"]);
        })
        .await
}
