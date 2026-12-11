use laravel::db::Transaction;

/// Opname fisik aset; petugasnya merujuk tabel `staff` milik modul sdm_payroll.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("akun_aset_opnames", |table| {
            table.id();
            table
                .foreign_id("aset_id")
                .references("akun_aset_inventaris")
                .cascade_on_delete();
            table.date("tanggal");
            table.boolean("fisik_ada").default(true);
            table.string("kondisi").length(20);
            table.string("petugas").length(120).nullable();
            table
                .foreign_id("petugas_id")
                .nullable()
                .references("staff")
                .null_on_delete();
            table.string("catatan").nullable();
            table.timestamps();
        })
        .await
}
