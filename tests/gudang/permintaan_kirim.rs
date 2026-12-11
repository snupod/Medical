//! Test proses `gudang_permintaan_kirim`: klinik membuat permintaan barang, gudang
//! mengirim konfirmasinya, klinik menerima item, dan penolakan mengembalikan stok.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Klinik membuat permintaan; kode request berikutnya, rincian, dan statusnya terbaca.
#[laravel::test(app = aplikasi_uji)]
async fn alur_gudang_permintaan_kirim(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-permintaan@example.com").await?;
    dukungan::pengaturan_web(true).await?;
    dukungan::daftar_barang("Paracetamol", "OBT-0001").await?;

    let hari = app::kernel::waktu::tanggal(app::adaptor::waktu::sekarang()).expect("tanggal sah");
    let kode_dinamis = format!("KKA-{}-00001", hari.to_string().replace('-', ""));
    app.post("/gudang/permintaan-barang")
        .acting_as(&pengguna)
        .from("/gudang/permintaan-barang")
        .json(dukungan::form_permintaan(
            kode_dinamis.as_str(),
            "OBT-0001",
            "Paracetamol",
            3,
        ))
        .await
        .assert_redirect()
        .assert_session_has(
            "success",
            "Permintaan barang berhasil dibuat dan dikirim ke Master Gudang!",
        );

    let status: String = db::query!("SELECT status FROM permintaan_barangs")
        .scalar()
        .await?
        .expect("permintaan");
    assert_eq!(status, "0");
    assert_eq!(db::table("permintaan_barang_details").count().await?, 1);

    app.get("/api/permintaan-barang/get-last-kode")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "kode_request": kode_dinamis.replace("00001", "00002") }));

    app.get(format!("/api/permintaan-barang/{kode}", kode = kode_dinamis))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("details.0.kode_barang", "OBT-0001")
        .assert_json_path("details.0.jumlah", 3);

    Ok(())
}

/// Gudang mengirim konfirmasi lewat endpoint klinik, lalu klinik menerimanya: stok
/// klinik dan harga jual klinik terbentuk, status menjadi 3 bila kosong.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_gudang_permintaan_kirim_terima_item(app: Application) -> laravel::Result<()> {
    let _gudang = dukungan::pengguna_gudang("gudang-kirim-gudang@example.com").await?;
    let klinik = dukungan::pengguna_gudang("gudang-kirim-klinik@example.com").await?;
    dukungan::pengaturan_web(false).await?;

    laravel::model::create!(app::modules::gudang::PermintaanBarang {
        kode_request: "KKA-20261210-00001".to_owned(),
        kode_klinik: "KKA".to_owned(),
        nama_klinik: "Klinik Uji".to_owned(),
        status: "2".to_owned(),
        tanggal_input: "2026-12-10".to_owned(),
    })
    .await?;
    laravel::model::create!(app::modules::gudang::PermintaanBarangKonfirmasi {
        kode_request: "KKA-20261210-00001".to_owned(),
        nama_klinik: "Klinik Uji".to_owned(),
        tanggal_request: "2026-12-10".to_owned(),
        kode_obat_alkes: "OBT-0001".to_owned(),
        nama_obat_alkes: "Paracetamol".to_owned(),
        harga_dasar: "1000".to_owned(),
        qty: 4,
        jenis_barang: Some("obat".to_owned()),
        tanggal_terima_obat: "2026-12-10".to_owned(),
        expired: None,
    })
    .await?;
    laravel::model::create!(app::modules::gudang::SettingHargaJual {
        harga_jual_1: "10".to_owned(),
        harga_jual_2: "20".to_owned(),
        harga_jual_3: "30".to_owned(),
        embalase_poin: "0".to_owned(),
    })
    .await?;

    app.post("/api/permintaan-barang/terima-item")
        .acting_as(&klinik)
        .json(json!({
            "kode_request": "KKA-20261210-00001",
            "item": { "id": id_konfirmasi().await?, "qty": 4 },
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Item berhasil diterima" }));

    let stok: (String, String) = db::query!("SELECT kode_obat_alkes, qty FROM stok_obat_klinik")
        .select_as()
        .await?
        .into_iter()
        .next()
        .expect("stok klinik terbentuk");
    assert_eq!(stok, ("OBT-0001".to_owned(), "4".to_owned()));

    let harga: (String, String) = db::query!("SELECT harga_dasar, harga_jual_1 FROM daftar_harga_jual_kliniks")
        .select_as()
        .await?
        .into_iter()
        .next()
        .expect("harga klinik terbentuk");
    assert_eq!(
        harga,
        ("1000".to_owned(), "1100".to_owned()),
        "harga jual 1 = dasar + 10%"
    );

    let status: String = db::query!("SELECT status FROM permintaan_barangs")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "3", "tanpa sisa konfirmasi status jadi diterima");
    assert_eq!(db::table("permintaan_barang_konfirmasi").count().await?, 0);

    Ok(())
}

/// Kode request yang sudah dipakai ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_permintaan_kirim_kode_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-kirim-salah@example.com").await?;
    dukungan::pengaturan_web(false).await?;

    app.post("/gudang/permintaan-barang")
        .acting_as(&pengguna)
        .from("/gudang/permintaan-barang")
        .json(dukungan::form_permintaan("KKA-20261210-00001", "OBT-0001", "Obat", 1))
        .await
        .assert_redirect();

    app.post("/gudang/permintaan-barang")
        .acting_as(&pengguna)
        .from("/gudang/permintaan-barang")
        .json(dukungan::form_permintaan("KKA-20261210-00001", "OBT-0001", "Obat", 1))
        .await
        .assert_status(422);

    Ok(())
}

/// Rincian konfirmasi menurut kode hanya menampilkan baris klinik itu.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_permintaan_kirim_rincian_konfirmasi(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-kirim-rincian@example.com").await?;
    dukungan::pengaturan_web(false).await?;

    laravel::model::create!(app::modules::gudang::PermintaanBarangKonfirmasi {
        kode_request: "KKA-20261210-00001".to_owned(),
        nama_klinik: "Klinik Lain".to_owned(),
        tanggal_request: "2026-12-10".to_owned(),
        kode_obat_alkes: "OBT-0001".to_owned(),
        nama_obat_alkes: "Paracetamol".to_owned(),
        harga_dasar: "1000".to_owned(),
        qty: 2,
        jenis_barang: Some("obat".to_owned()),
        tanggal_terima_obat: "2026-12-10".to_owned(),
        expired: None,
    })
    .await?;

    app.get("/api/permintaan-barang/get-detail/KKA-20261210-00001")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "isMaster": false }));

    Ok(())
}

/// Menolak seluruh data mengembalikan stok ke gudang dan membiarkan permintaan lain utuh.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_permintaan_kirim_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-kirim-hening@example.com").await?;
    dukungan::pengaturan_web(true).await?;

    laravel::model::create!(app::modules::gudang::PermintaanBarang {
        kode_request: "KKA-20261210-00001".to_owned(),
        kode_klinik: "KKA".to_owned(),
        nama_klinik: "Klinik Uji".to_owned(),
        status: "2".to_owned(),
        tanggal_input: "2026-12-10".to_owned(),
    })
    .await?;
    laravel::model::create!(app::modules::gudang::PermintaanBarangKonfirmasi {
        kode_request: "KKA-20261210-00001".to_owned(),
        nama_klinik: "Klinik Uji".to_owned(),
        tanggal_request: "2026-12-10".to_owned(),
        kode_obat_alkes: "OBT-0001".to_owned(),
        nama_obat_alkes: "Paracetamol".to_owned(),
        harga_dasar: "1000".to_owned(),
        qty: 2,
        jenis_barang: Some("obat".to_owned()),
        tanggal_terima_obat: "2026-12-10".to_owned(),
        expired: None,
    })
    .await?;

    app.post("/api/permintaan-barang/tolak-data")
        .acting_as(&pengguna)
        .json(json!({ "kode_request": "KKA-20261210-00001" }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Stok berhasil dikembalikan ke gudang lokal." }));

    let status: String = db::query!("SELECT status FROM permintaan_barangs")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "4");
    let sisa: i64 = db::query!("SELECT qty FROM stok_barangs")
        .scalar()
        .await?
        .expect("stok kembali");
    assert_eq!(sisa, 2);
    assert_eq!(db::table("permintaan_barang_konfirmasi").count().await?, 0);

    Ok(())
}

/// Id konfirmasi pertama.
async fn id_konfirmasi() -> laravel::Result<i64> {
    db::query!("SELECT id FROM permintaan_barang_konfirmasi LIMIT 1")
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("konfirmasi tidak ada"))
}
