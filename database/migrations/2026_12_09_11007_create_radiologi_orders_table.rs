use laravel::db::Transaction;

/// Order radiologi; hasilnya deskriptif sehingga tidak ada rentang rujukan maupun bendera otomatis.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("radiologi_orders", |table| {
            table.id();
            // Episode asal permintaan, mis. 'pendaftaran'.
            table.string("episode_type").length(40);
            table.integer("episode_id").nullable();
            table.foreign_id("pasien_id").nullable().constrained().null_on_delete();
            table.foreign_id("pendaftaran_id").nullable().constrained().null_on_delete();
            table.foreign_id("dokter_id").nullable().constrained().null_on_delete();
            // Modality permintaan, mis. 'CT' atau 'USG'; bukan kunci asing karena nama modality
            // berbeda antar instalasi dan bridging.
            table.string("modality").length(20).nullable();
            // rutin | segera | darurat
            table.string("prioritas").length(20).default("rutin");
            table.timestamp("tanggal");
            table.timestamp("target_baca").nullable();
            // draf | diverifikasi | selesai_dibaca | dibatalkan
            table.string("status").length(30).default("draf");
            // Hamil menentukan boleh tidaknya pemaparan radiasi; null berarti belum diketahui.
            table.boolean("hamil").nullable();
            table.integer("berat_badan_kg").nullable();
            table.text("catatan").nullable();
            table.integer("dibuat_oleh").nullable();
            table.integer("diverifikasi_oleh").nullable();
            table.timestamp("diverifikasi_pada").nullable();
            table.timestamps();

            table.index(["episode_type", "episode_id"]).name("radiologi_orders_episode_idx");
            table.index("status").name("radiologi_orders_status_idx");
            table.index("prioritas").name("radiologi_orders_prioritas_idx");
        })
        .await
}
