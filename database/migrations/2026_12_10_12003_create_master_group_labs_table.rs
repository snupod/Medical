use laravel::db::Transaction;

/// Group laboratorium (`master_group_labs`) dan itemnya (`master_group_tindakan_labs`): paket
/// parameter (CBC, kimia darah, dan seterusnya) yang dipilih sekali klik pada form order lab.
/// Tabel `master_group_pemeriksaans` lama tidak dibuat ulang: tidak dibaca halaman mana pun
/// (hanya modelnya yang ada), lihat `tests/paritas_skema.rs`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("master_group_labs", |table| {
            table.id();
            table.string("nama").length(100).unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("master_group_tindakan_labs", |table| {
            table.id();
            table.foreign_id("group_id").references("master_group_labs").cascade_on_delete();
            table.foreign_id("parameter_id").references("lab_parameters").cascade_on_delete();
            table.tiny_integer("urutan").unsigned().default(0);
            table.timestamps();
            table.unique(["group_id", "parameter_id"]);
        })
        .await
}
