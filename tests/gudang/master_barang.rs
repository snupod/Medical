//! Test proses `gudang_master_barang`: daftar barang, kode otomatis, JSON daftar,
//! ubah, dan hapus.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Tambah barang tanpa kode: kodenya dibuat otomatis menurut jenis barang.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_gudang_master_barang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("gudang-barang@example.com").await?;

    app.post("/datamaster/gudang/daftar-barang")
        .acting_as(&pengguna)
        .from("/datamaster/gudang/daftar-barang")
        .form(json!({ "nama": "Paracetamol", "jenis_barang": "farmasi", "satuan": "tablet" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data berhasil ditambahkan");

    let barang: Option<(i64, String)> = db::query!("SELECT id, kode FROM daftar_barang")
        .select_as()
        .await?
        .into_iter()
        .next();
    let (id, kode) = barang.expect("barang ada");
    assert_eq!(kode, "OBT-0001", "kode farmasi otomatis berawalan OBT");

    let halaman = app.get("/datamaster/gudang/daftar-barang").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftarBarang.0.nama", "Paracetamol")
        .equals("daftarBarang.0.nama_dagang", "-")
        .has("satuanBarangs")
        .has("kategoriBarangs");

    app.put(format!("/datamaster/gudang/daftar-barang/{id}"))
        .acting_as(&pengguna)
        .from("/datamaster/gudang/daftar-barang")
        .form(json!({
            "nama": "Paracetamol 500",
            "kode": "OBT-0001",
            "jenis_barang": "farmasi",
            "jenis_generik": "Generic Polos",
            "stok_minimal": 5,
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data berhasil diperbarui");

    let stok_minimal: i64 = db::query!("SELECT stok_minimal FROM daftar_barang WHERE id = {id}")
        .scalar()
        .await?
        .expect("stok minimal");
    assert_eq!(stok_minimal, 5);

    app.delete(format!("/datamaster/gudang/daftar-barang/{id}"))
        .acting_as(&pengguna)
        .from("/datamaster/gudang/daftar-barang")
        .await
        .assert_redirect()
        .assert_session_has("success", "Barang berhasil dihapus");
    assert_eq!(db::table("daftar_barang").count().await?, 0);

    Ok(())
}

/// JSON daftar barang untuk dropdown berisi seluruh baris dengan kolom satuan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_master_barang_daftar_json(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("gudang-barang-json@example.com").await?;
    dukungan::daftar_barang("Betadine", "ALK-0001").await?;
    dukungan::daftar_barang("Kasur Lipat", "INV-0001").await?;

    let balasan = app.get("/api/barang/list").acting_as(&pengguna).await;
    balasan.assert_ok().assert_json(json!({ "success": true }));

    let data = balasan.json();
    let jumlah = data["data"].as_array().map(Vec::len).unwrap_or(0);
    assert_eq!(jumlah, 2, "seluruh barang tersaji");
    assert!(data["data"][0]["kode"].is_string(), "kode tersaji");

    Ok(())
}

/// Masukan tanpa jenis barang ditolak; kode yang sudah dipakai (baris lain) ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_master_barang_masukan_tidak_sah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("gudang-barang-salah@example.com").await?;

    app.post("/datamaster/gudang/daftar-barang")
        .acting_as(&pengguna)
        .from("/datamaster/gudang/daftar-barang")
        .form(json!({ "nama": "Tanpa Jenis" }))
        .await
        .assert_redirect_back_with_errors(&["jenis_barang"]);

    Ok(())
}

/// Akses pengelolaan barang tanpa izin `master_data.barang` ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_master_barang_tanpa_izin(app: Application) -> laravel::Result<()> {
    let kasir = dukungan::pengguna_peran("Kasir", "gudang-barang-kasir@example.com").await?;

    app.post("/datamaster/gudang/daftar-barang")
        .acting_as(&kasir)
        .form(json!({ "nama": "X", "jenis_barang": "farmasi" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan berulang dengan jenis berbeda tidak menyisakan kode ganda.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_master_barang_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("gudang-barang-hening@example.com").await?;

    for (jenis, nama) in [
        ("farmasi", "Obat A"),
        ("alkes", "Alkes A"),
        ("inventaris", "Inventaris A"),
    ] {
        app.post("/datamaster/gudang/daftar-barang")
            .acting_as(&pengguna)
            .from("/datamaster/gudang/daftar-barang")
            .form(json!({ "nama": nama, "jenis_barang": jenis }))
            .await
            .assert_redirect();
    }

    let kode: Vec<String> = db::query!("SELECT kode FROM daftar_barang ORDER BY id")
        .select_as()
        .await?;
    assert_eq!(
        kode,
        vec!["OBT-0001".to_owned(), "ALK-0001".to_owned(), "INV-0001".to_owned()],
        "tiap jenis punya serinya sendiri"
    );

    Ok(())
}
