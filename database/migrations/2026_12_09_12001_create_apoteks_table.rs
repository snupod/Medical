use laravel::db::Transaction;

/// Faktur apotek. Kolom nominal lama berupa teks (`sub_total`, `total`, `embalase_poin`,
/// `tanggal`, `status_kasir`) menjadi angka/tanggal pada skema ini; seluruhnya tercatat di
/// `PERUBAHAN` `tests/paritas_skema.rs`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apoteks", |table| {
            table.id();
            table.string("kode_faktur").unique();
            table.string("no_rm").nullable();
            table
                .foreign_id("pasien_id")
                .nullable()
                .references("pasiens")
                .null_on_delete();
            table.string("no_rawat").nullable();
            table.string("nama");
            table.string("alamat").nullable();
            table.date("tanggal");
            table.string("jenis_resep");
            table.string("jenis_rawat").default("RAWAT JALAN");
            table.string("poli").nullable();
            table
                .foreign_id("poli_id")
                .nullable()
                .references("polis")
                .null_on_delete();
            table.string("dokter").nullable();
            table
                .foreign_id("dokter_id")
                .nullable()
                .references("dokters")
                .null_on_delete();
            table.string("penjamin");
            table
                .foreign_id("penjamin_id")
                .nullable()
                .references("penjamins")
                .null_on_delete();
            table.decimal("embalase_poin", 14, 2).default(0.0);
            table.decimal("sub_total", 14, 2).default(0.0);
            table.decimal("embis_total", 14, 2).default(0.0);
            table.decimal("total", 14, 2).default(0.0);
            table.string("note_apotek").nullable();
            table.integer("status_kasir").default(0);
            table.timestamps();
        })
        .await
}
