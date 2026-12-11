//! Test proses `gudang_master_harga`: pengaturan harga jual klinik dan utama, daftar
//! harga jual, sinkron, dan harga dasar untuk permintaan.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Simpan pengaturan harga jual klinik, buat pengaturan utama, lalu sinkron klinik
/// dari utama; embalase klinik dipertahankan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_gudang_master_harga(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("gudang-harga@example.com").await?;

    app.post("/api/setting-harga-jual")
        .acting_as(&pengguna)
        .json(json!({
            "harga_jual_1": "10%",
            "harga_jual_2": "15%",
            "harga_jual_3": "20%",
            "embalase_poin": "5",
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Setting harga jual berhasil ditambahkan!" }));

    let harga_simpan: (String, String, String) =
        db::query!("SELECT harga_jual_1, harga_jual_2, harga_jual_3 FROM setting__harga__juals")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("pengaturan klinik");
    assert_eq!(
        harga_simpan,
        ("10".to_owned(), "15".to_owned(), "20".to_owned()),
        "simbol dibuang"
    );

    app.post("/api/setting-harga-jual-utama")
        .acting_as(&pengguna)
        .json(json!({
            "harga_jual_1": "30%",
            "harga_jual_2": "35%",
            "harga_jual_3": "40%",
            "setting_waktu": "3",
            "satuan_waktu": "bulan",
        }))
        .await
        .assert_ok();

    app.post("/api/setting-harga-jual/sync-from-utama")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Data harga jual berhasil disinkronkan dari Gudang Utama" }));

    let (klinik, _utama): (String, String) = db::query!(
        "SELECT k.harga_jual_1, u.harga_jual_1
         FROM setting__harga__juals k
         CROSS JOIN setting_harga_jual_utamas u"
    )
    .select_as()
    .await?
    .into_iter()
    .next()
    .expect("dua pengaturan");
    assert_eq!(klinik, "30", "harga klinik mengikuti utama");

    app.get("/api/setting-harga-jual/get-settings")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("settingHargaJualUtama.setting_waktu", "3");

    Ok(())
}

/// Halaman daftar harga jual dan modal ubah pengaturan utama beserta hapusnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_gudang_master_harga_daftar_dan_utama(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("gudang-harga-daftar@example.com").await?;

    app.post("/api/setting-harga-jual-utama")
        .acting_as(&pengguna)
        .json(json!({ "harga_jual_1": "1", "harga_jual_2": "2", "harga_jual_3": "3" }))
        .await
        .assert_ok();
    let id_utama: i64 = db::query!("SELECT id FROM setting_harga_jual_utamas")
        .scalar()
        .await?
        .expect("pengaturan utama");

    app.post("/datamaster/gudang/daftar-harga-jual")
        .acting_as(&pengguna)
        .from("/datamaster/gudang/daftar-harga-jual")
        .form(json!({
            "kode_obat_alkes": "OBT-0001",
            "nama_obat_alkes": "Paracetamol",
            "harga_dasar": "1000",
            "harga_jual_1": "1100",
            "diskon": "0",
            "ppn": "0",
            "tanggal_obat_masuk": "2026-12-01",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Daftar Harga Jual berhasil ditambahkan");

    let id: i64 = db::query!("SELECT id FROM daftar_harga_juals")
        .scalar()
        .await?
        .expect("harga ada");
    let halaman = app
        .get("/datamaster/gudang/daftar-harga-jual")
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftarHargaJuals.0.harga_dasar", "1000");

    app.put(format!("/datamaster/gudang/daftar-harga-jual/{id}"))
        .acting_as(&pengguna)
        .from("/datamaster/gudang/daftar-harga-jual")
        .form(json!({
            "kode_obat_alkes": "OBT-0001",
            "nama_obat_alkes": "Paracetamol",
            "harga_dasar": "1200",
            "harga_jual_1": "1300",
            "diskon": "0",
            "ppn": "0",
            "tanggal_obat_masuk": "2026-12-01",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Daftar Harga Jual berhasil diupdate");

    app.put(format!("/datamaster/gudang/setting-harga-jual-utama/{id_utama}"))
        .acting_as(&pengguna)
        .from("/datamaster/gudang/daftar-harga-jual")
        .form(json!({ "harga_jual_1": "5", "harga_jual_2": "6", "harga_jual_3": "7" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Setting Harga Jual Utama berhasil diupdate");

    app.delete(format!("/datamaster/gudang/setting-harga-jual-utama/{id_utama}"))
        .acting_as(&pengguna)
        .from("/datamaster/gudang/daftar-harga-jual")
        .await
        .assert_redirect()
        .assert_session_has("success", "Setting Harga Jual Utama berhasil dihapus");
    assert_eq!(db::table("setting_harga_jual_utamas").count().await?, 0);

    Ok(())
}

/// Pengaturan tanpa nilai wajib ditolak; sinkron tanpa pengaturan utama menjawab pesan lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_master_harga_masukan_tidak_sah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("gudang-harga-salah@example.com").await?;

    app.post("/api/setting-harga-jual")
        .acting_as(&pengguna)
        .json(json!({ "harga_jual_1": "10%" }))
        .await
        .assert_status(422);

    app.post("/api/setting-harga-jual/sync-from-utama")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({
            "success": false,
            "message": "Setting Harga Jual Utama belum ada. Silakan atur terlebih dahulu di Gudang Utama.",
        }));

    Ok(())
}

/// Harga dasar tertinggi dalam jendela waktu pengaturan utama (rute get-harga-dasar).
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_master_harga_harga_dasar_tertinggi(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("gudang-harga-dasar@example.com").await?;

    laravel::model::create!(app::modules::gudang::DaftarHargaJual {
        kode_obat_alkes: "OBT-0001".to_owned(),
        nama_obat_alkes: "Paracetamol".to_owned(),
        harga_dasar: "1000".to_owned(),
        harga_jual_1: Some("1100".to_owned()),
        diskon: "0".to_owned(),
        ppn: "0".to_owned(),
        tanggal_obat_masuk: "2026-11-01".to_owned(),
        jenis: "utama".to_owned(),
    })
    .await?;
    laravel::model::create!(app::modules::gudang::DaftarHargaJual {
        kode_obat_alkes: "OBT-0001".to_owned(),
        nama_obat_alkes: "Paracetamol".to_owned(),
        harga_dasar: "1200".to_owned(),
        harga_jual_1: Some("1300".to_owned()),
        diskon: "0".to_owned(),
        ppn: "0".to_owned(),
        tanggal_obat_masuk: "2026-12-01".to_owned(),
        jenis: "utama".to_owned(),
    })
    .await?;

    app.get("/api/daftar-permintaan-barang/get-harga-dasar/OBT-0001")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "harga_dasar": "1200" }));

    Ok(())
}

/// Sinkron berulang tetap satu baris pengaturan klinik, tanpa ganda.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_master_harga_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("gudang-harga-hening@example.com").await?;

    app.post("/api/setting-harga-jual-utama")
        .acting_as(&pengguna)
        .json(json!({ "harga_jual_1": "1", "harga_jual_2": "2", "harga_jual_3": "3" }))
        .await
        .assert_ok();
    for _ in 0..2 {
        app.post("/api/setting-harga-jual/sync-from-utama")
            .acting_as(&pengguna)
            .await
            .assert_ok()
            .assert_json(json!({ "success": true }));
    }

    assert_eq!(db::table("setting__harga__juals").count().await?, 1);

    Ok(())
}
