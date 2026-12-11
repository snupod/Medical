use laravel::db::Transaction;

/// Katalog RL Kemenkes (meniru `refrl` SIMGOS): daftar golongan sebab penyakit per formulir,
/// jangkauan ICD-10 sesuai format resmi SIRS.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rl_golongan_penyakits", |table| {
            table.id();
            table.string("form").length(20);
            table.integer("id_jenis").unsigned();
            table.small_integer("urut").unsigned();
            table.text("deskripsi");
            table.string("kode").length(120).nullable();
            table.string("kode_hirarki").length(120).nullable();
            table.string("kode_icd").length(300).nullable();
            table.unique(["form", "id_jenis", "urut"]);
            table.index(["form"]);
        })
        .await
}
