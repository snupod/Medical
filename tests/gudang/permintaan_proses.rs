//! Test proses `gudang_permintaan_proses`: gudang utama memeriksa ketersediaan,
//! memproses permintaan (stok berkurang, buku keluar dan konfirmasi tercatat),
//! mengonfirmasi, dan halaman buku data barang keluar.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Proses permintaan: stok berkurang berurut, buku keluar dan konfirmasi tercatat,
/// status menjadi 2; halaman buku keluar menampilkan kelompoknya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_gudang_permintaan_proses(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-proses@example.com").await?;
    dukungan::pengaturan_web(true).await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 6, "2027-01-01", "2026-01-01").await?;

    laravel::model::create!(app::modules::gudang::PermintaanBarang {
        kode_request: "KKA-20261210-00001".to_owned(),
        kode_klinik: "KKA".to_owned(),
        nama_klinik: "Klinik Uji".to_owned(),
        status: "1".to_owned(),
        tanggal_input: "2026-12-10".to_owned(),
    })
    .await?;

    app.post("/api/daftar-permintaan-barang/proses-permintaan")
        .acting_as(&pengguna)
        .json(json!({
            "kode_request": "KKA-20261210-00001",
            "tanggal_request": "2026-12-10",
            "nama_klinik": "Klinik Uji",
            "items": [{
                "kode_obat": "OBT-0001",
                "jumlah": 4,
                "jenis_barang": "obat",
                "harga_dasar": "Rp 1.000",
            }],
        }))
        .await
        .assert_ok()
        .assert_json(
            json!({ "success": true, "message": "Permintaan berhasil diproses dan client telah diberitahu!" }),
        );

    let sisa: i64 = db::query!("SELECT qty FROM stok_barangs")
        .scalar()
        .await?
        .expect("sisa stok");
    assert_eq!(sisa, 2);
    assert_eq!(db::table("data_barang_keluar").count().await?, 1);
    assert_eq!(db::table("permintaan_barang_konfirmasi").count().await?, 1);

    let status: String = db::query!("SELECT status FROM permintaan_barangs")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "2");

    let keluar: (i64, String) = db::query!("SELECT qty, harga_dasar FROM data_barang_keluar")
        .select_as()
        .await?
        .into_iter()
        .next()
        .expect("buku keluar");
    assert_eq!(keluar, (4, "1000".to_owned()), "harga dasar dibersihkan dari simbol");

    let halaman = app
        .get("/gudang/data-barang-keluar?search=KKA")
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("pagination.total", 1)
        .equals("dataBarangKeluar.0.qty", 4);

    Ok(())
}

/// Konfirmasi permintaan menaikkan statusnya; rincian menampilkan ketersediaan
/// dikurangi stok minimal.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_permintaan_proses_konfirmasi_dan_rincian(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-proses-konfirmasi@example.com").await?;
    dukungan::pengaturan_web(true).await?;
    dukungan::daftar_barang("Paracetamol", "OBT-0001").await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 6, "2027-01-01", "2026-01-01").await?;

    laravel::model::create!(app::modules::gudang::PermintaanBarang {
        kode_request: "KKA-20261210-00001".to_owned(),
        kode_klinik: "KKA".to_owned(),
        nama_klinik: "Klinik Uji".to_owned(),
        status: "0".to_owned(),
        tanggal_input: "2026-12-10".to_owned(),
    })
    .await?;

    app.post("/api/daftar-permintaan-barang/konfirmasi")
        .acting_as(&pengguna)
        .json(json!({ "detail_kode_request": "KKA-20261210-00001", "detail_tanggal": "2026-12-10" }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Permintaan berhasil dikonfirmasi" }));

    let status: String = db::query!("SELECT status FROM permintaan_barangs")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "1");

    laravel::model::create!(app::modules::gudang::PermintaanBarangDetail {
        kode_request: "KKA-20261210-00001".to_owned(),
        kode_obat_alkes: "OBT-0001".to_owned(),
        nama_obat_alkes: "Paracetamol".to_owned(),
        qty: 7,
        jenis_barang: Some("obat".to_owned()),
    })
    .await?;

    app.get("/api/daftar-permintaan-barang/get-detail/KKA-20261210-00001")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("details.0.stock_tersedia", 6)
        .assert_json_path("details.0.stok_minimal", 2)
        .assert_json_path("details.0.stok_tersedia_dikurangi_minimal", 4)
        .assert_json_path("details.0.cukup_stok", false);

    Ok(())
}

/// Permintaan melebihi stok (dikurangi stok minimal) ditolak dengan pesan lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_permintaan_proses_stok_kurang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-proses-salah@example.com").await?;
    dukungan::pengaturan_web(true).await?;
    dukungan::daftar_barang("Paracetamol", "OBT-0001").await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 3, "2027-01-01", "2026-01-01").await?;

    laravel::model::create!(app::modules::gudang::PermintaanBarang {
        kode_request: "KKA-20261210-00001".to_owned(),
        kode_klinik: "KKA".to_owned(),
        nama_klinik: "Klinik Uji".to_owned(),
        status: "1".to_owned(),
        tanggal_input: "2026-12-10".to_owned(),
    })
    .await?;

    app.post("/api/daftar-permintaan-barang/proses-permintaan")
        .acting_as(&pengguna)
        .json(json!({
            "kode_request": "KKA-20261210-00001",
            "tanggal_request": "2026-12-10",
            "nama_klinik": "Klinik Uji",
            "items": [{ "kode_obat": "OBT-0001", "jumlah": 5, "jenis_barang": "obat" }],
        }))
        .await
        .assert_status(422)
        .assert_json(json!({
            "success": false,
            "message": "Stok tidak cukup untuk obat/alkes dengan kode OBT-0001. Dibutuhkan: 5, tersedia (dikurangi stok minimal): 1",
        }));

    let status: String = db::query!("SELECT status FROM permintaan_barangs")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "1", "status tidak berubah bila gagal");
    assert_eq!(db::table("data_barang_keluar").count().await?, 0);

    Ok(())
}

/// Halaman daftar permintaan ditolak bagi instalasi klinik.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_permintaan_proses_bukan_master(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-proses-klinik@example.com").await?;
    dukungan::pengaturan_web(false).await?;

    app.get("/gudang/daftar-permintaan-barang")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("message", "Hanya Master Gudang yang dapat mengakses halaman ini!");

    Ok(())
}

/// Memproses dua barang berurutan tidak menyisakan stok negatif maupun buku keluar ganda.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_permintaan_proses_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-proses-hening@example.com").await?;
    dukungan::pengaturan_web(true).await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 5, "2027-01-01", "2026-01-01").await?;
    dukungan::stok_barang("OBT-0002", "Amoksisilin", 5, "2027-01-01", "2026-01-01").await?;

    laravel::model::create!(app::modules::gudang::PermintaanBarang {
        kode_request: "KKA-20261210-00001".to_owned(),
        kode_klinik: "KKA".to_owned(),
        nama_klinik: "Klinik Uji".to_owned(),
        status: "1".to_owned(),
        tanggal_input: "2026-12-10".to_owned(),
    })
    .await?;

    app.post("/api/daftar-permintaan-barang/proses-permintaan")
        .acting_as(&pengguna)
        .json(json!({
            "kode_request": "KKA-20261210-00001",
            "tanggal_request": "2026-12-10",
            "nama_klinik": "Klinik Uji",
            "items": [
                { "kode_obat": "OBT-0001", "jumlah": 2, "jenis_barang": "obat", "harga_dasar": "1000" },
                { "kode_obat": "OBT-0002", "jumlah": 2, "jenis_barang": "obat", "harga_dasar": "1000" },
            ],
        }))
        .await
        .assert_ok();

    let negatif: i64 = db::query!("SELECT COUNT(*) FROM stok_barangs WHERE qty < 0")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(negatif, 0, "tidak ada stok negatif");
    assert_eq!(db::table("data_barang_keluar").count().await?, 2);

    Ok(())
}

/// Halaman cetak faktur pengiriman menampilkan baris konfirmasi pengirimannya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_permintaan_proses_cetak_faktur(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-proses-cetak@example.com").await?;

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
    })
    .await?;

    app.get("/gudang/permintaan-barang/KKA-20261210-00001/cetak")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .component("module/gudang/permintaan-barang/cetak")
        .equals("cetak.kode_request", "KKA-20261210-00001")
        .equals("cetak.nama_klinik", "Klinik Uji")
        .equals("cetak.total_invoice", 1)
        .equals("cetak.items.0.nama_obat_alkes", "Paracetamol");

    Ok(())
}

/// Kode request tanpa konfirmasi pengiriman menjawab 404 pada cetakan.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_permintaan_proses_cetak_tak_ada(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-proses-cetak-salah@example.com").await?;

    app.get("/gudang/permintaan-barang/KKA-TAK-ADA/cetak")
        .acting_as(&pengguna)
        .await
        .assert_status(404);

    Ok(())
}
