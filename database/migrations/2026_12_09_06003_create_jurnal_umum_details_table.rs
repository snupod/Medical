use laravel::db::Transaction;

/// Baris jurnal umum; setiap baris merujuk satu COA.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("jurnal_umum_details", |table| {
            table.id();
            table
                .foreign_id("jurnal_id")
                .references("jurnal_umums")
                .cascade_on_delete();
            table
                .foreign_id("coa_id")
                .references("akun_coas")
                .restrict_on_delete();
            table.decimal("debit", 14, 2).default(0.0);
            table.decimal("kredit", 14, 2).default(0.0);
            table.timestamps();
            table.index("jurnal_id");
        })
        .await
}
