use laravel::db::Transaction;

/// Master dropdown SOAP: jenis diet, makanan, HTT pemeriksaan beserta subpemeriksaannya, dan
/// penggunaan obat (lama 161606, 161617, 161557, 161558, 161649).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("jenis_diets", |table| {
            table.id();
            table.string("nama").length(150);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("makanans", |table| {
            table.id();
            table.string("nama").length(150);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("htt_pemeriksaans", |table| {
            table.id();
            table.string("nama_pemeriksaan").length(150);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("htt_subpemeriksaans", |table| {
            table.id();
            table.string("nama").length(150);
            table.foreign_id("htt_pemeriksaan_id").references("htt_pemeriksaans").cascade_on_delete();
            table.timestamps();

            table.index("htt_pemeriksaan_id");
        })
        .await?;

    tx.schema()
        .create("penggunaan_obats", |table| {
            table.id();
            table.string("nama").length(150);
            table.timestamps();
        })
        .await
}
