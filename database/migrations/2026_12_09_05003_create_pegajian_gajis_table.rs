use laravel::db::Transaction;

/// Pegajian gaji satu pegawai untuk satu periode; `nomor` berformat `PGJ-{periode}-{pegawai}`
/// dan menjadikan penyajian gaji idempoten.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pegajian_gajis", |table| {
            table.id();
            table.string("nomor").length(40).unique();
            table
                .foreign_id("user_id")
                .references("users")
                .cascade_on_delete();
            table
                .foreign_id("periode_id")
                .references("payroll_periodes")
                .cascade_on_delete();
            table
                .foreign_id("jabatan_id")
                .nullable()
                .references("jabatan_sdms")
                .null_on_delete();
            table.float("jumlah");
            table.float("potongan").default(0.0);
            table.float("tunjangan").default(0.0);
            table.string("catatan").nullable();
            table.timestamps();
            // Ditambah migrasi lama 2026-10-15 (pajak dan metode).
            table.string("status_ptkp").length(8).default("TK/0");
            table.boolean("npwp").default(true);
            table.float("iuran_pensiun").default(0.0);
            table.float("bruto").default(0.0);
            table.float("pph21").default(0.0);
            table.string("metode_pph").length(10).default("ter");
        })
        .await
}
