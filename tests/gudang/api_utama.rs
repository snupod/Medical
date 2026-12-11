//! Test proses `gudang_api_utama`: endpoint server-ke-server gudang utama dan klinik
//! yang dijaga kunci API.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

const KUNCI: &str = "kunci-uji-gudang";

fn aplikasi_uji() -> Application {
    app::testing::configure().with_env("GUDANG_API_KEY", KUNCI).create()
}

fn aplikasi_tanpa_kunci() -> Application {
    app::testing::configure().create()
}

/// Stok, info barang, harga jual, dan daftar barang gudang utama terbaca dengan
/// kunci yang sah; tanpa kunci ditolak 401.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_gudang_api_utama(app: Application) -> laravel::Result<()> {
    dukungan::pengaturan_web(true).await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 7, "2027-01-01", "2026-01-01").await?;
    dukungan::daftar_barang("Paracetamol", "OBT-0001").await?;
    laravel::model::create!(app::modules::gudang::SettingHargaJualUtama {
        harga_jual_1: "10".to_owned(),
        harga_jual_2: "20".to_owned(),
        harga_jual_3: "30".to_owned(),
    })
    .await?;

    app.get("/api/gudang-utama/stok/OBT-0001")
        .header("x-gudang-api-key", KUNCI)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("data.stok", 7)
        .assert_json_path("data.sumber", "lokal");

    app.get("/api/gudang-utama/info-barang/OBT-0001")
        .header("x-gudang-api-key", KUNCI)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("data.nama_obat", "Paracetamol")
        .assert_json_path("data.stok", 7);

    app.get("/api/gudang-utama/harga-jual")
        .header("x-gudang-api-key", KUNCI)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Data harga jual berhasil diambil dari Gudang Utama" }))
        .assert_json_path("data.harga_jual_1", "10");

    app.get("/api/gudang-utama/daftar-barang")
        .header("x-gudang-api-key", KUNCI)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("data.0.stok", 7)
        .assert_json_path("total", 1);

    app.get("/api/gudang-utama/stok/OBT-0001")
        .await
        .assert_unauthorized()
        .assert_json(json!({
            "success": false,
            "error": "Unauthorized",
            "message": "API key required untuk mengakses endpoint gudang utama",
        }));

    Ok(())
}

/// Permintaan lewat API gudang utama: dibuat beserta rinciannya; status ditolak
/// mengembalikan stoknya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_gudang_api_utama_permintaan(app: Application) -> laravel::Result<()> {
    dukungan::pengaturan_web(true).await?;

    app.post("/api/gudang-utama/permintaan-barang")
        .header("x-gudang-api-key", KUNCI)
        .json(json!({
            "kode_request": "KKA-20261210-00001",
            "kode_klinik": "KKA",
            "nama_klinik": "Klinik Uji",
            "status": "0",
            "items": [{
                "kode_barang": "OBT-0001",
                "nama_barang": "Paracetamol",
                "jumlah": 2,
                "jenis_barang": "obat",
            }],
        }))
        .await
        .assert_created()
        .assert_json(json!({ "success": true, "message": "Permintaan barang berhasil dibuat" }));

    assert_eq!(db::table("permintaan_barangs").count().await?, 1);
    assert_eq!(db::table("permintaan_barang_details").count().await?, 1);

    app.post("/api/gudang-utama/update-status-permintaan")
        .header("x-gudang-api-key", KUNCI)
        .json(json!({
            "kode_request": "KKA-20261210-00001",
            "status": "4",
            "items": [{
                "kode_obat_alkes": "OBT-0001",
                "nama_obat_alkes": "Paracetamol",
                "qty": 2,
                "jenis_barang": "obat",
                "expired": "2027-01-01",
            }],
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "message": "Stok berhasil dikembalikan dan status permintaan diperbarui menjadi ditolak",
        }));

    let status: String = db::query!("SELECT status FROM permintaan_barangs")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "4");
    let stok: i64 = db::query!("SELECT qty FROM stok_barangs")
        .scalar()
        .await?
        .expect("stok kembali");
    assert_eq!(stok, 2);

    Ok(())
}

/// Kunci yang salah ditolak; sinkron stok tanpa kunci tidak pernah sampai aksi.
#[laravel::test(app = aplikasi_tanpa_kunci)]
async fn gagal_gudang_api_utama_tanpa_kunci(app: Application) -> laravel::Result<()> {
    // Middleware lama memeriksa konfigurasi kunci server lebih dulu: belum
    // dikonfigurasi dijawab 500, bukan 401.
    app.post("/api/gudang-utama/update-stok")
        .header("x-api-key", "kunci-salah")
        .json(json!({ "kode_obat": "OBT-0001", "qty": 1, "type": "add" }))
        .await
        .assert_status(500);

    Ok(())
}

/// Perbarui stok satu barang: tambah, kurangi, dan set; barang tak dikenal dijawab.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_api_utama_perbarui_stok(app: Application) -> laravel::Result<()> {
    dukungan::pengaturan_web(true).await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 5, "2027-01-01", "2026-01-01").await?;

    app.post("/api/gudang-utama/update-stok")
        .header("x-gudang-api-key", KUNCI)
        .json(json!({ "kode_obat": "OBT-0001", "qty": 2, "type": "add" }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("data.new_qty", 7)
        .assert_json_path("data.old_qty", 5);

    app.post("/api/gudang-utama/update-stok")
        .header("x-gudang-api-key", KUNCI)
        .json(json!({ "kode_obat": "OBT-0001", "qty": 3, "type": "subtract" }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("data.new_qty", 4);

    app.post("/api/gudang-utama/update-stok")
        .header("x-gudang-api-key", KUNCI)
        .json(json!({ "kode_obat": "OBT-0009", "qty": 1, "type": "add" }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": false, "error": "Barang tidak ditemukan" }));

    Ok(())
}

/// Sinkron stok massal hanya memperbarui kode yang dikenal dan melaporkan sisanya.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_api_utama_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    dukungan::pengaturan_web(true).await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 5, "2027-01-01", "2026-01-01").await?;

    app.post("/api/gudang-utama/sync-stok")
        .header("x-gudang-api-key", KUNCI)
        .json(json!({
            "items": [
                { "kode_obat": "OBT-0001", "qty": 9 },
                { "kode_obat": "OBT-9999", "qty": 1 },
            ],
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("data.total_synced", 1)
        .assert_json_path("data.total_errors", 1)
        .assert_json_path("data.errors.0.error", "Barang tidak ditemukan");

    let stok: i64 = db::query!("SELECT qty FROM stok_barangs")
        .scalar()
        .await?
        .expect("stok");
    assert_eq!(stok, 9, "kode yang dikenal diperbarui");
    assert_eq!(
        db::table("stok_barangs").count().await?,
        1,
        "kode asing tidak dibuatkan stok"
    );

    Ok(())
}
