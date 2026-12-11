use laravel::db::Transaction;

/// Kolom teks opsional master barang, persis seperti aplikasi lama.
const TEKS_OPSIONAL: [&str; 15] = [
    "jenis_barang",
    "nama_dagang",
    "jenis_inventaris",
    "satuan",
    "jenis_formularium",
    "kfa_kode",
    "nama_industri",
    "merek",
    "satuan_kecil",
    "satuan_sedang",
    "satuan_besar",
    "penyimpanan",
    "jenis_obat",
    "jenis_generik",
    "bentuk_obat",
];

/// Master daftar barang (`daftar_barang` lama, termasuk kolom `bhp` dan `stok_minimal`
/// hasil migrasi tambahannya).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("daftar_barang", |table| {
            table.id();
            table.string("user_input").nullable();
            table.string("kode").nullable().unique();
            table.string("nama");
            table.string("barcode").nullable();
            table.integer("gudang_kategori").nullable();
            table.integer("nilai_satuan_kecil").nullable();
            table.integer("nilai_satuan_sedang").nullable();
            table.integer("nilai_satuan_besar").nullable();
            table.integer("stok_minimal").nullable();
            table.string("bhp").nullable();
            table.text("deskripsi").nullable();
            table.timestamps();

            for kolom in TEKS_OPSIONAL {
                table.string(kolom).nullable();
            }

            table.index("gudang_kategori");
            table.index("barcode");
        })
        .await
}
