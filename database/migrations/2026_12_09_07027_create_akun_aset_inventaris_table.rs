use laravel::db::Transaction;

/// Aset inventaris yang disusutkan 5% setahun sampai 20 tahun.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("akun_aset_inventaris", |table| {
            table.id();
            table.string("nomor").length(30).unique();
            table.string("nama").length(150);
            table.string("kategori").length(60);
            table.decimal("harga_beli", 14, 2).default(0.0);
            table.string("nomor_dokumen").length(40).nullable();
            table.boolean("dipakai").default(true);
            table.date("tanggal_terima").nullable();
            table.integer("umur_tahun").nullable();
            table.string("lokasi").length(120).nullable();
            table.string("kondisi").length(20).default("baik");
            table.timestamps();
        })
        .await
}
